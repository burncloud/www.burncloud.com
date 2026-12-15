#!/usr/bin/env python3
"""Audit a generated bilingual site offline. Exit 0 on success, 1 for findings, 2 for input errors."""

import argparse
from collections import Counter, defaultdict
from dataclasses import dataclass
from html.parser import HTMLParser
import json
from pathlib import Path
import posixpath
import re
import sys
from urllib.parse import unquote, urljoin, urlsplit
import xml.etree.ElementTree as ET


LANGS = {"en": "", "zh-CN": "/zh-cn"}
ROUTES = ("/", "/models/", "/gpu/", "/docs/", "/contact/", "/pay/")
PAGES = {prefix + route: (lang, route) for lang, prefix in LANGS.items() for route in ROUTES}
PUBLIC = {path for path, (_, route) in PAGES.items() if route != "/pay/"}
VOID = set("area base br col embed hr img input link meta param source track wbr".split())
CONTROL = {"button", "input", "select", "textarea"}
SECRET = re.compile(
    rb"-----BEGIN (?:[A-Z0-9 ]+ )?PRIVATE KEY-----"
    rb"|\b(?:AKIA|ASIA)[A-Z0-9]{16}\b"
    rb"|\b(?:sk-|[sr]k_live_|gh[pousr]_|github_pat_|xox[baprs]-)[a-zA-Z0-9_-]{20,}"
    rb"|(?i:\b(?:api[_-]?key|client[_-]?secret|access[_-]?token|password)['\x22]?\s*[:=]\s*['\x22]"
    rb"(?!your|example|replace|placeholder|demo)[a-z0-9_./+=-]{16,}['\x22])"
)


@dataclass
class Element:
    tag: str
    attrs: dict
    line: int
    parent: object
    text: str = ""

    def get(self, name):
        return self.attrs.get(name, "").strip()

    def ancestor(self, tag):
        node = self.parent
        while node is not None and node.tag != tag:
            node = node.parent
        return node


class Document(HTMLParser):
    def __init__(self, source):
        super().__init__()
        self.tags = defaultdict(list)
        self.ids = {}
        self.duplicates = set()
        self.top = None
        self.feed(source)
        self.close()

    def handle_starttag(self, tag, attrs):
        node = Element(tag, {k: v or "" for k, v in attrs}, self.getpos()[0], self.top)
        self.tags[tag].append(node)
        key = node.get("id")
        if key:
            if key in self.ids:
                self.duplicates.add(key)
            self.ids[key] = node
        if tag == "img":
            self.handle_data(node.get("alt"))
        if tag not in VOID:
            self.top = node

    def handle_endtag(self, tag):
        if self.top is not None:
            node = self.top if self.top.tag == tag else self.top.ancestor(tag)
            if node:
                self.top = node.parent

    def handle_data(self, data):
        node = self.top
        while node:
            node.text += data
            node = node.parent

    def links(self, rel):
        return [n for n in self.tags["link"] if rel in n.get("rel").lower().split()
                and n.ancestor("head")]

    def meta(self, name):
        return [n.get("content") for n in self.tags["meta"]
                if n.get("name").lower() == name and n.ancestor("head")]


def check_accessibility(doc, error):
    for key in sorted(doc.duplicates):
        error("duplicate id", doc.ids[key])
    for img in doc.tags["img"]:
        if "alt" not in img.attrs:
            error("img missing alt (use alt=\"\" for decorative images)", img)
    labels = set()
    for label in doc.tags["label"]:
        if "for" in label.attrs:
            target = doc.ids.get(label.get("for"))
            if not target or target.tag not in CONTROL | {"meter", "output", "progress"}:
                error("label for does not identify a control", label)
            elif label.text.strip():
                labels.add(label.get("for"))
    for tag in sorted(CONTROL):
        for node in doc.tags[tag]:
            kind = node.get("type").lower()
            if tag == "input" and kind in ("hidden", "submit", "reset"):
                continue
            refs = node.get("aria-labelledby").split()
            if any(key not in doc.ids for key in refs):
                error("aria-labelledby refers to a missing id", node)
            if node.get("aria-label") or any(doc.ids[key].text.strip() for key in refs if key in doc.ids):
                continue
            label = node.ancestor("label")
            if (node.get("id") in labels or (label and "for" not in label.attrs and label.text.strip())
                    or (tag == "button" and node.text.strip())
                    or (tag == "input" and kind == "image" and node.get("alt"))
                    or (tag == "input" and kind == "button" and node.get("value"))):
                continue
            error(f"{tag} has no accessible label", node)


def check_page(doc, path, origin, titles, error):
    lang, route = PAGES[path]
    if len(doc.tags["html"]) != 1 or doc.tags["html"][0].get("lang").lower() != lang.lower():
        error(f"expected html lang={lang}")
    for tag in ("title", "h1"):
        nodes = [node for node in doc.tags[tag] if node.ancestor("head" if tag == "title" else "body")]
        if len(nodes) != 1 or not nodes[0].text.strip():
            error(f"expected one nonempty {tag}")
        elif tag == "title":
            title = " ".join(nodes[0].text.casefold().split())
            if title in titles:
                error(f"duplicate title, also on {titles[title]}")
            titles[title] = path
    desc = doc.meta("description")
    if len(desc) != 1 or not desc[0]:
        error("expected one nonempty meta description")
    directives = set(re.split(r"[\s,]+", " ".join(doc.meta("robots")).lower()))
    noindex = bool(directives & {"none", "noindex"})
    if path in PUBLIC and noindex:
        error("public page has noindex")
    if path not in PUBLIC and (not noindex or "index" in directives):
        error("payment page must have robots noindex")
    if [node.get("href") for node in doc.links("canonical")] != [origin + path]:
        error(f"expected one absolute canonical URL for {path}")
    for code, prefix in LANGS.items():
        targets = [n.get("href") for n in doc.links("alternate") if n.get("hreflang").lower() == code.lower()]
        if targets != [origin + prefix + route]:
            error(f"expected one absolute {code} alternate for {prefix + route}")
    scripts = [n for n in doc.tags["script"] if n.get("type").lower().split(";")[0] == "application/ld+json"]
    if not scripts:
        error("missing JSON-LD")
    for script in scripts:
        try:
            value = json.loads(script.text)
        except ValueError:
            error("invalid JSON-LD syntax", script)
            continue
        entries = value if isinstance(value, list) else [value]
        if not entries or not all(isinstance(item, dict) and item.get("@context")
                                  and (item.get("@type") or item.get("@graph")) for item in entries):
            error("expected JSON-LD object(s) with @context and @type or @graph", script)


def css_urls(source):
    source = re.sub(r"/\*.*?\*/", "", source, flags=re.S)
    return re.findall(r"""(?:url\(\s*['"]?|@import\s+['"])([^'"\s)]+)""", source, re.I)


def references(doc):
    for tag, nodes in doc.tags.items():
        for node in nodes:
            for attr in ("href", "src", "poster", "action", "formaction", "xlink:href"):
                if attr in node.attrs and tag != "base":
                    yield node, node.get(attr)
            if tag == "object" and node.get("data"):
                yield node, node.get("data")
            if tag == "meta" and (node.get("property") or node.get("name")) in {"og:image", "twitter:image"}:
                yield node, node.get("content")
            for candidate in re.finditer(r"(?:^|,\s*)(\S+?)(?=\s|,\s|$)", node.get("srcset")):
                yield node, candidate.group(1)
            for url in css_urls(node.text if tag == "style" else node.get("style")):
                yield node, url


def check_crawling(files, origin, errors):
    robots = files.get("/robots.txt", b"").decode("utf-8-sig")
    maps, agents, rules = [], [], []
    in_rules = False
    for line in robots.splitlines():
        field, _, value = line.split("#", 1)[0].partition(":")
        field, value = field.strip().lower(), value.strip()
        if field == "sitemap":
            maps.append(value)
        elif field == "user-agent":
            if in_rules:
                agents = []
            agents.append(value)
            in_rules = False
        elif field in {"disallow", "allow"}:
            in_rules = True
            if "*" in agents and value:
                pattern = re.escape(value.removesuffix("$")).replace(r"\*", ".*")
                rules.append((len(value), field == "allow", pattern + ("$" if value.endswith("$") else "")))
    if origin + "/sitemap.xml" not in maps:
        errors.append("/robots.txt: expected an absolute Sitemap directive for /sitemap.xml")
    for path in sorted(PUBLIC):
        matches = [(length, allow) for length, allow, pattern in rules if re.match(pattern, path)]
        if matches and not max(matches)[1]:
            errors.append(f"/robots.txt: wildcard agent blocked from {path}")
    try:
        tree = ET.fromstring(files.get("/sitemap.xml", b""))
    except ET.ParseError:
        errors.append("/sitemap.xml: missing or invalid XML")
        return
    if tree.tag.split("}")[-1] != "urlset":
        errors.append("/sitemap.xml: expected urlset root")
    urls = Counter((loc.text or "").strip() for loc in tree.findall("{*}url/{*}loc"))
    for path in sorted(PUBLIC):
        if urls.pop(origin + path, 0) != 1:
            errors.append(f"/sitemap.xml: expected exactly one canonical entry for {path}")
    if urls:
        errors.append("/sitemap.xml: unexpected URLs (exclude payment, error and noncanonical pages)")


def audit(files):
    """Keys are root-relative URLs beginning with /, values are bytes."""
    errors, titles, docs = [], {}, {}
    for filename, data in files.items():
        if SECRET.search(data) or re.search(r"/(?:\.env(?:\..*)?|id_rsa|id_ed25519|[^/]+\.key)$", filename):
            errors.append(f"{filename}: possible credential or private file (contents redacted)")
        if filename.endswith(".html"):
            docs[filename] = Document(data.decode("utf-8-sig"))
    for path in PAGES:
        if path + "index.html" not in docs:
            errors.append(f"{path}: missing index.html")
    if "/index.html" not in docs:
        return errors, 0
    canonical = docs["/index.html"].links("canonical")
    home = urlsplit(canonical[0].get("href") if canonical else "")
    if home.scheme not in ("https", "http") or not home.hostname or home.username is not None:
        errors.append("/: missing or invalid absolute homepage canonical, cannot infer site origin")
        return errors, 0
    origin = f"{home.scheme}://{home.netloc}"
    check_crawling(files, origin, errors)
    checked = 0
    svg_ids = {}

    def check_link(base, url, error, node=None):
        nonlocal checked
        if not url and node and node.tag not in {"form", "a"}:
            error("empty asset reference", node)
            return
        # Existing company policy documents stay on the legacy origin. Check them separately before cutover.
        if url in {"https://www.burncloud.com/privacy.html", "https://www.burncloud.com/terms.html"}:
            return
        target = urlsplit(urljoin(base, url))
        if target.scheme in {"file", "javascript"}:
            error("unsafe URL scheme", node)
            return
        if target.scheme not in {"http", "https"} or target.netloc.lower() != home.netloc.lower():
            return
        checked += 1
        path = posixpath.normpath(unquote(target.path or "/"))
        if target.path.endswith("/") or path not in files:
            path = path.rstrip("/") + "/index.html"
        if path not in files:
            error(f"missing local target {target.path}", node)
            return
        fragment = unquote(target.fragment).split(":~:text=", 1)[0]
        if fragment and path in docs:
            doc = docs[path]
            if fragment not in doc.ids and fragment.lower() != "top" and not any(
                    a.get("name") == fragment for a in doc.tags["a"]):
                error(f"missing fragment #{fragment} on {path}", node)
        if fragment and path.endswith(".svg"):
            if path not in svg_ids:
                svg_ids[path] = {n.get("id") for n in ET.fromstring(files[path]).iter()}
            if fragment not in svg_ids[path]:
                error(f"missing SVG fragment #{fragment} on {path}", node)

    for filename, doc in docs.items():
        path = filename.removesuffix("/index.html") + "/" if filename.endswith("/index.html") else filename

        def error(message, node=None):
            location = f"{path}:{node.line}" if node else path
            errors.append(f"{location}: {message}")

        if path in PAGES:
            check_page(doc, path, origin, titles, error)
        check_accessibility(doc, error)
        base = origin + path
        if doc.tags["base"]:
            base = urljoin(base, doc.tags["base"][0].get("href"))
        for node, url in references(doc):
            check_link(base, url, error, node)
    for filename, data in files.items():
        if filename.endswith(".css"):
            for url in css_urls(data.decode("utf-8-sig")):
                check_link(origin + filename, url, lambda message, _: errors.append(f"{filename}: {message}"))
    return errors, checked


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("dist", type=Path, help="directory containing the generated index.html")
    root = parser.parse_args().dist
    if not root.is_dir():
        parser.error("dist must be an existing directory")
    try:
        files = {}
        for path in sorted(root.rglob("*")):
            if path.is_symlink():
                parser.error("dist must contain regular files and directories only")
            if path.is_file():
                files["/" + path.relative_to(root).as_posix()] = path.read_bytes()
        errors, checked = audit(files)
    except OSError as exc:
        parser.error(f"cannot read site files ({exc.strerror})")
    except (ValueError, ET.ParseError, LookupError) as exc:
        print(f"FAIL: malformed URL, text or XML ({type(exc).__name__})", file=sys.stderr)
        return 1
    if errors:
        for message in errors:
            print("ERROR", SECRET.sub(b"[redacted]", message.encode()).decode(), file=sys.stderr)
        print(f"FAIL: {len(errors)} finding(s), {checked} local references checked", file=sys.stderr)
        return 1
    print(f"PASS: {len(PAGES)} localized pages, {len(PUBLIC)} sitemap entries, "
          f"{checked} local references, {len(files)} files scanned for credential patterns")
    return 0


if __name__ == "__main__":
    sys.exit(main())
