// Run with node --test. All API responses and the Airwallex SDK are local fakes.
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { setImmediate as flush } from 'node:timers/promises';
import test from 'node:test';
import { Script } from 'node:vm';

const asset = new URL('../assets/pay.js', import.meta.url);
const ui = new Script(readFileSync(existsSync(asset) ? asset :
  new URL('../burncloud-web/assets/pay.js', import.meta.url), 'utf8'), { filename: 'pay.js' });
const token = 'abcdef01'.repeat(8);
const secret = 'fake_client_secret_for_ui_test';
const checkoutKey = 'bc:checkout';
const origin = 'https://shop.example.test';
const order = {
  order_id: 'ui_test123-45', amount_minor: 2599, currency: 'USD', status: 'issued',
  environment: 'demo', expires_at: Math.floor(Date.now() / 1000) + 3600,
};
const checkout = {
  ...order, status: 'pending', intent_id: 'int_ui_example', client_secret: secret,
  success_url: origin + '/pay/', country_code: 'US',
};
const clone = value => JSON.parse(JSON.stringify(value));

// Each VM owns its page, click handlers, API fixtures and SDK stub. Nothing goes online.
async function page(t, {
  url = origin + '/pay/#token=' + token, open = order, status = order,
  payment = checkout, complete = { ...order, status: 'succeeded' }, failSDK, session = new Map(),
} = {}) {
  const location = new URL(url);
  const dom = {}, requests = [], scripts = [], init = [], redirects = [], publicData = [];
  const sessionWrites = [], ordersAtRedirect = [];
  const timers = new Set();
  for (const name of ['button', 'refresh', 'message', 'order', 'amount', 'state', 'detail', 'env', 'retry']) {
    dom[name] = {
      hidden: ['button', 'detail', 'refresh'].includes(name), disabled: false,
      set textContent(value) { this.text = String(value); publicData.push(this.text); },
      get textContent() { return this.text ?? ''; },
      addEventListener(type, fn) { this[type] = fn; },
    };
  }
  function append(script) {
    scripts.push(script.src);
    queueMicrotask(() => {
      if (failSDK === 'load') return script.onerror();
      context.AirwallexComponentsSDK = {
        async init(options) {
          init.push(clone(options));
          if (failSDK === 'init') throw new Error(secret);
          return { payments: { async redirectToCheckout(data) {
            ordersAtRedirect.push(session.get(checkoutKey));
            redirects.push(clone(data));
            if (failSDK === 'redirect') throw new Error(secret);
          } } };
        },
      };
      script.onload();
    });
  }
  const record = (...data) => publicData.push(data.map(v => v instanceof Error ? v.message : v));
  const context = {
    location, URL, URLSearchParams, Headers,
    setTimeout(fn) { timers.add(fn); return fn; },
    clearTimeout(fn) { timers.delete(fn); },
    console: { log: record, warn: record, error: record, debug: record, info: record },
    localStorage: { setItem: record },
    sessionStorage: {
      getItem(key) { return session.get(String(key)) ?? null; },
      setItem(key, value) {
        sessionWrites.push([String(key), String(value)]);
        session.set(String(key), String(value));
      },
      removeItem(key) { session.delete(String(key)); },
    },
    history: { replaceState(data, title, path) {
      record(data, title, path);
      location.href = new URL(path, location).href;
    } },
    document: {
      documentElement: { lang: location.pathname.startsWith('/zh-cn/') ? 'zh-CN' : 'en' },
      getElementById: id => id.startsWith('pay-') && dom[id.slice(4)],
      createElement: tagName => ({ tagName }),
      head: { appendChild: append, append },
    },
    async fetch(path, options = {}) {
      const target = new URL(path, location);
      const headers = Object.fromEntries(new Headers(options.headers));
      requests.push({ ...options, url: target.href, method: options.method ?? 'GET', headers });
      record(location.href);
      const reply = { open, status, checkout: payment, 'mock/complete': complete }[
        target.pathname.slice('/api/pay/'.length)];
      if (reply instanceof Error) throw reply;
      if (reply instanceof Response) return reply;
      return Response.json(reply);
    },
  };
  context.window = context;
  t.after(() => {
    // A token can only be sent once to /open. A client secret can only go to the SDK.
    assert.ok(requests.filter(r => r.url === location.origin + '/api/pay/open').length <= 1);
    for (const { url, method, headers, body, credentials, redirect, cache, referrerPolicy } of requests) {
      assert.equal(new URL(url).origin, location.origin);
      assert.equal(new URL(url).search, '');
      assert.equal(credentials, 'same-origin');
      assert.equal(redirect, 'error');
      assert.equal(cache, 'no-store');
      assert.equal(referrerPolicy, 'same-origin');
      record(url, headers);
      if (url === location.origin + '/api/pay/open') {
        assert.equal(method, 'POST');
        assert.equal(headers['content-type'], 'application/json');
        assert.deepEqual(JSON.parse(body), { token });
      } else assert.ok(!body);
    }
    record(location.href, scripts, init, dom, context.document.cookie, context.localStorage, context.sessionStorage);
    record(sessionWrites, [...session]);
    for (const [key, value] of sessionWrites) {
      assert.equal(key, checkoutKey);
      assert.match(value, /^[A-Za-z0-9][A-Za-z0-9_-]{0,63}$/);
    }
    for (const { client_secret, ...rest } of redirects) {
      assert.equal(client_secret, secret);
      record(rest);
    }
    const serialized = JSON.stringify(publicData);
    assert.ok(!serialized.includes(token), 'fragment token leaked');
    assert.ok(!serialized.includes(secret), 'client secret leaked');
  });
  ui.runInNewContext(context);
  await flush();
  return {
    dom, location, scripts, init, redirects, requests, timers, ordersAtRedirect,
    calls: () => requests.map(r => r.method + ' ' + new URL(r.url).pathname),
    async click(name = 'button') {
      // Dispatch directly even on disabled elements to exercise the handler's own lock.
      await dom[name].click();
      await flush();
    },
  };
}

for (const [environment, env] of [['demo', 'sandbox'], ['prod', 'prod']]) {
  test(environment + ' opens once, shows the order, blocks double clicks and redirects via SDK', async t => {
    const path = environment === 'demo' ? '/pay/' : '/zh-cn/pay/';
    const p = await page(t, {
      url: origin + path + '#token=' + token,
      open: { ...order, environment }, payment: { ...checkout, environment },
    });
    assert.equal(p.location.href, origin + path);
    assert.deepEqual(p.calls(), ['POST /api/pay/open']);
    assert.equal(p.scripts.length, 0);
    assert.equal(p.dom.order.textContent, order.order_id);
    assert.equal(p.dom.amount.textContent, 'USD 25.99');
    assert.equal(p.dom.button.hidden, false);
    assert.equal(p.dom.button.disabled, false);
    await Promise.all([p.click(), p.click(), p.click('refresh')]);
    await p.click();
    assert.deepEqual(p.calls(), ['POST /api/pay/open', 'POST /api/pay/checkout']);
    assert.equal(p.requests[1].headers['x-order-id'], order.order_id);
    assert.deepEqual(p.scripts, ['https://static.airwallex.com/components/sdk/v1/index.js']);
    assert.deepEqual(p.init, [{ env, enabledElements: ['payments'] }]);
    assert.equal(p.redirects.length, 1);
    assert.deepEqual(p.ordersAtRedirect, [order.order_id]);
    const data = p.redirects[0];
    assert.equal(data.env, env);
    assert.equal(data.mode, 'payment');
    assert.equal(data.successUrl, checkout.success_url);
    for (const key of ['intent_id', 'client_secret', 'currency', 'country_code']) {
      assert.equal(data[key], checkout[key], key);
    }
  });
}

test('a fresh token replaces the previous order in this tab and binds the first return request', async t => {
  const session = new Map([[checkoutKey, 'previous-order']]);
  const p = await page(t, { session });
  assert.deepEqual(p.calls(), ['POST /api/pay/open']);
  assert.equal(p.requests[0].headers['x-order-id'], undefined);
  assert.deepEqual([...session], [[checkoutKey, order.order_id]]);
  await p.click();
  assert.deepEqual(p.ordersAtRedirect, [order.order_id]);
  const back = await page(t, {
    session, url: p.redirects[0].successUrl, status: { ...order, status: 'succeeded' },
  });
  assert.deepEqual(back.calls(), ['GET /api/pay/status']);
  assert.equal(back.requests[0].headers['x-order-id'], order.order_id);
  assert.equal(back.dom.order.textContent, order.order_id);
  assert.equal(back.dom.state.textContent, 'Payment confirmed');
  assert.equal(back.dom.button.hidden, true);
});

for (const [scenario, status] of Object.entries({
  'server reports a conflict': new Response(secret, { status: 409 }),
  'another order is paid': { ...order, order_id: 'other-tab', status: 'succeeded' },
  'another order is payable': { ...order, order_id: 'other-tab' },
})) {
  test('return after cookie replacement refuses a different order when ' + scenario, async t => {
    const session = new Map([[checkoutKey, order.order_id]]);
    const p = await page(t, { url: origin + '/pay/', session, status });
    assert.equal(p.requests[0].headers['x-order-id'], order.order_id);
    assert.equal(p.dom.detail.hidden, true);
    assert.equal(p.dom.button.hidden, true);
    assert.equal(p.dom.refresh.hidden, true);
    assert.notEqual(p.dom.state.textContent, 'Payment confirmed');
    assert.notEqual(p.dom.order.textContent, 'other-tab');
    assert.notEqual(session.get(checkoutKey), 'other-tab');
    await p.click('refresh');
    await p.click();
    assert.deepEqual(p.calls(), ['GET /api/pay/status']);
    assert.equal(p.timers.size, 0);
    assert.equal(p.scripts.length, 0);
  });
}

test('a new tab can query status without a stored order and saves the ID before redirect', async t => {
  const p = await page(t, { url: origin + '/pay/' });
  assert.deepEqual(p.calls(), ['GET /api/pay/status']);
  assert.equal(p.requests[0].headers['x-order-id'], undefined);
  assert.equal(p.dom.order.textContent, order.order_id);
  await p.click();
  assert.equal(p.requests[1].headers['x-order-id'], order.order_id);
  assert.deepEqual(p.ordersAtRedirect, [order.order_id]);
});

for (const failure of ['throws', 'silently drops writes']) {
  test('no provider redirect when session storage ' + failure, async t => {
    const session = new Map();
    session.set = () => { if (failure === 'throws') throw new Error('Storage disabled'); };
    const p = await page(t, { session });
    assert.equal(p.dom.order.textContent, order.order_id);
    await p.click();
    assert.equal(p.dom.button.hidden, true);
    assert.equal(p.scripts.length, 0);
    assert.deepEqual(p.redirects, []);
  });
}

test('refresh reads server status and blocks further checkout after settlement', async t => {
  const p = await page(t, { status: { ...order, status: 'succeeded' } });
  const initial = p.dom.state.textContent;
  await p.click('refresh');
  assert.equal(initial, 'Awaiting payment');
  assert.equal(p.dom.state.textContent, 'Payment confirmed');
  assert.ok(p.dom.button.disabled || p.dom.button.hidden);
  await p.click();
  assert.deepEqual(p.calls(), ['POST /api/pay/open', 'GET /api/pay/status']);
  assert.equal(p.requests[1].headers['x-order-id'], order.order_id);
  assert.equal(p.scripts.length, 0);
});

test('pending return polls the same order until it is confirmed', async t => {
  const status = { ...order, status: 'pending' };
  const p = await page(t, { url: origin + '/pay/', status });
  assert.equal(p.dom.state.textContent, 'Awaiting confirmation');
  assert.equal(p.timers.size, 1);
  const [tick] = p.timers;
  p.timers.delete(tick);
  status.status = 'succeeded';
  await tick();
  assert.equal(p.timers.size, 0);
  assert.deepEqual(p.calls(), ['GET /api/pay/status', 'GET /api/pay/status']);
  assert.equal(p.requests[1].headers['x-order-id'], order.order_id);
  assert.equal(p.dom.state.textContent, 'Payment confirmed');
  assert.equal(p.dom.button.hidden, true);
});

test('a refresh that returns a different order blocks payment and hides old details', async t => {
  const p = await page(t, { status: { ...order, order_id: 'different-order', status: 'succeeded' } });
  await p.click('refresh');
  assert.equal(p.dom.detail.hidden, true);
  assert.equal(p.dom.button.hidden, true);
  assert.notEqual(p.dom.state.textContent, 'Payment confirmed');
  await p.click();
  assert.deepEqual(p.calls(), ['POST /api/pay/open', 'GET /api/pay/status']);
});

test('return query cannot authorize payment or establish success', async t => {
  const p = await page(t, { url: origin + '/pay/?status=succeeded', status: order });
  assert.deepEqual(p.calls(), ['GET /api/pay/status']);
  assert.equal(p.location.href, origin + '/pay/');
  assert.equal(p.dom.state.textContent, 'Awaiting payment');
  assert.equal(p.dom.order.textContent, order.order_id);
  assert.equal(p.dom.button.disabled, false);
  assert.equal(p.scripts.length, 0);
});

for (const hash of ['#token=bad', '#token=' + token + 'f', '#token=' + token + '&token=' + token]) {
  test('rejects malformed or ambiguous fragment of length ' + hash.length, async t => {
    const p = await page(t, { url: origin + '/pay/' + hash });
    assert.equal(p.location.hash, '');
    await p.click();
    assert.deepEqual(p.calls(), []);
    assert.equal(p.scripts.length, 0);
  });
}

for (const status of ['succeeded', 'cancelled', 'expired', 'review', 'unknown']) {
  test('prevents payment when order status is ' + status, async t => {
    const p = await page(t, { open: { ...order, status } });
    assert.ok(p.dom.button.disabled || p.dom.button.hidden);
    await p.click();
    assert.deepEqual(p.calls(), ['POST /api/pay/open']);
    assert.equal(p.scripts.length, 0);
  });
}

for (const [reason, change] of Object.entries({
  'array status': { status: ['succeeded'] },
  'array currency': { currency: ['USD'] },
  'unsupported currency': { currency: 'JPY' },
  'unrecognized environment': { environment: 'production' },
  'invalid identifier': { order_id: 'wrong id' },
  'identifier containing a period': { order_id: 'bad.id' },
  'identifier starting with punctuation': { order_id: '-bad-id' },
  'oversized identifier': { order_id: 'a'.repeat(65) },
  'zero amount': { amount_minor: 0 },
  'amount above maximum': { amount_minor: 100_000_000 },
  'fractional amount': { amount_minor: 10.5 },
  'unsafe integer amount': { amount_minor: Number.MAX_SAFE_INTEGER + 1 },
  'missing expiry': { expires_at: undefined },
})) {
  test('rejects order with ' + reason, async t => {
    const p = await page(t, { open: { ...order, ...change } });
    assert.equal(p.dom.detail.hidden, true);
    assert.equal(p.dom.button.hidden, true);
    assert.notEqual(p.dom.state.textContent, 'Payment confirmed');
    await p.click();
    assert.deepEqual(p.calls(), ['POST /api/pay/open']);
  });
}

test('every supported currency shows two decimal places, including price limits', async t => {
  for (const currency of ['USD', 'HKD', 'SGD', 'AUD', 'EUR', 'GBP', 'CNY', 'CAD']) {
    const max = currency === 'CAD';
    const open = { ...order, currency, amount_minor: max ? 99_999_999 : 1, order_id: 'x'.repeat(max ? 64 : 1) };
    const p = await page(t, { open });
    assert.equal(p.dom.amount.textContent, currency + (max ? ' 999999.99' : ' 0.01'));
    assert.equal(p.dom.button.hidden, false);
  }
});

for (const [reason, change] of Object.entries({
  'missing success URL': { success_url: undefined },
  'different origin': { success_url: 'https://other.example.test/pay/' },
  'different path': { success_url: origin + '/other/' },
  'unexpected query': { success_url: checkout.success_url + '?status=succeeded' },
  'missing intent': { intent_id: '' },
  'missing secret': { client_secret: '' },
  'different order': { order_id: 'another-order' },
  'changed amount': { amount_minor: 1 },
  'changed currency': { currency: 'EUR' },
  'changed environment': { environment: 'prod' },
  'cancelled order': { status: 'cancelled' },
  'expired order': { expires_at: 1 },
})) {
  test('blocks checkout with ' + reason, async t => {
    const p = await page(t, { payment: { ...checkout, ...change } });
    await p.click();
    assert.deepEqual(p.calls(), ['POST /api/pay/open', 'POST /api/pay/checkout']);
    assert.deepEqual(p.redirects, []);
    assert.equal(p.scripts.length, 0);
    assert.equal(p.dom.button.hidden, true);
  });
}

for (const failSDK of ['load', 'init', 'redirect']) {
  test('reports SDK ' + failSDK + ' failure without exposing details', async t => {
    const p = await page(t, { failSDK });
    await p.click();
    assert.match(p.dom.message.textContent, /check the order status/i);
    assert.equal(p.dom.button.hidden, true);
    assert.equal(p.dom.refresh.hidden, false);
    assert.equal(p.scripts.length, 1);
    assert.equal(p.redirects.length, failSDK === 'redirect' ? 1 : 0);
  });
}

test('invalid optional country code never reaches the SDK', async t => {
  const p = await page(t, { payment: { ...checkout, country_code: ['US'] } });
  await p.click();
  assert.equal(p.redirects.length, 1);
  assert.ok(!Object.hasOwn(p.redirects[0], 'country_code'));
});

test('a non-HTTPS success URL cannot launch provider checkout, even on the same host', async t => {
  const url = 'http://shop.example.test/pay/';
  const p = await page(t, { url: url + '#token=' + token, payment: { ...checkout, success_url: url } });
  await p.click();
  assert.equal(p.scripts.length, 0);
  assert.equal(p.dom.button.hidden, true);
});

for (const [reason, open] of Object.entries({
  forbidden: new Response(secret, { status: 403 }),
  unavailable: new Response(secret, { status: 503 }),
  'invalid JSON': new Response(secret),
  'network failure': new Error(secret),
})) {
  test('failed exchange (' + reason + ') cannot fall back to a previous session', async t => {
    const p = await page(t, { open });
    assert.equal(p.dom.refresh.hidden, true);
    assert.equal(p.dom.button.hidden, true);
    await p.click('refresh');
    await p.click();
    assert.deepEqual(p.calls(), ['POST /api/pay/open']);
    assert.equal(p.scripts.length, 0);
  });
}

test('a stale session error cannot trigger payment', async t => {
  const p = await page(t, { payment: new Response(secret, { status: 409 }) });
  await p.click();
  assert.deepEqual(p.calls(), ['POST /api/pay/open', 'POST /api/pay/checkout']);
  assert.equal(p.dom.detail.hidden, true);
  assert.equal(p.dom.refresh.hidden, true);
  assert.equal(p.scripts.length, 0);
});

test('mock mode only completes locally and never loads the provider SDK', async t => {
  const local = 'http://127.0.0.1:8080';
  const mock = { ...order, environment: 'mock' };
  const p = await page(t, {
    url: local + '/pay/#token=' + token, open: mock,
    payment: { ...mock, status: 'pending', success_url: local + '/pay/' },
    complete: { ...mock, status: 'succeeded' },
  });
  await p.click();
  assert.deepEqual(p.calls(), ['POST /api/pay/open', 'POST /api/pay/checkout', 'POST /api/pay/mock/complete']);
  assert.equal(p.requests[2].headers['x-order-id'], order.order_id);
  assert.equal(p.dom.state.textContent, 'Payment confirmed');
  assert.equal(p.scripts.length, 0);
  assert.ok(p.dom.button.disabled || p.dom.button.hidden);
});

test('remote origin cannot use mock mode', async t => {
  const mock = { ...order, environment: 'mock' };
  const p = await page(t, { open: mock, payment: { ...mock, status: 'pending' } });
  await p.click();
  assert.deepEqual(p.calls(), ['POST /api/pay/open']);
  assert.equal(p.scripts.length, 0);
});

test('a conflict on the same order allows status reconciliation but no repeat charge', async t => {
  const p = await page(t, {
    payment: Response.json({error: 'order_conflict'}, {status: 409}),
    status: {...order, status: 'succeeded'}
  });
  await p.click();
  assert.equal(p.dom.button.hidden, true);
  assert.equal(p.dom.detail.hidden, false);
  assert.equal(p.dom.refresh.hidden, false);
  assert.match(p.dom.message.textContent,/Refresh the status/);
  await p.click('refresh');
  assert.equal(p.dom.state.textContent, 'Payment confirmed');
  assert.equal(p.scripts.length, 0);
});
