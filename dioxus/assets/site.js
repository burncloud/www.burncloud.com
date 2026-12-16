(() => {
  'use strict';
  const $=id=>document.getElementById(id);
  const lang=document.documentElement.lang;
  const t=(en,cn)=>lang.startsWith('zh')?cn:en;
  const setMenu=(open)=>{
    $('menu').setAttribute('aria-expanded',String(open));
    $('nav').classList.toggle('expanded',open);
  };
  $('menu')?.addEventListener('click',()=>setMenu(!$('nav').classList.contains('expanded')));
  document.addEventListener('keydown',e=>{
    if(e.key==='Escape'&&$('nav')?.classList.contains('expanded')){setMenu(false);$('menu').focus();}
  });
  document.addEventListener('click',e=>{
    if($('nav') && !e.target.closest('#menu')) setMenu(false);
  });
  async function copy(button,text) {
    const original=button.dataset.default || button.textContent;
    button.dataset.default=original;
    let ok=false;
    try {await navigator.clipboard.writeText(text);ok=true;}
    catch {
      const area=document.createElement('textarea');
      area.value=text;
      area.style.cssText='position:fixed;inset:0;opacity:0';
      document.body.append(area);
      area.select();
      try {ok=document.execCommand('copy');} catch {ok=false;}
      area.remove();
      if(!ok)window.prompt(t('Copy this text','复制以下内容'),text);
    }
    button.classList.add('done');
    button.textContent=ok?t('Copied','已复制'):t('Select text','手动复制');
    setTimeout(()=>{button.textContent=original;button.classList.remove('done');},2000);
  }
  for(const panel of document.querySelectorAll('.code')){
    const blocks=[...panel.querySelectorAll('pre')];
    const tabs=[...panel.querySelectorAll('[data-example]')];
    let current=0;
    for(const block of blocks){
      const code=block.querySelector('code');
      const parts=code.textContent.split(/(".*?"|\b(?:from|import|curl|const|await|new|false|true|print|OpenAI)\b|\bBURNCLOUD_\w+)/g);
      code.textContent='';
      for(const [i,s] of parts.entries()){
        if(!(i%2)){code.append(document.createTextNode(s)); continue;}
        const span=document.createElement('span');
        span.className=s.includes('BURNCLOUD_')?'variable':s.startsWith('"')?'str':'keyword';
        span.textContent=s;
        code.append(span);
      }
    }
    tabs.forEach((tab,i)=>tab.addEventListener('click',()=>{
      current=i;
      tabs.forEach((item,j)=>item.setAttribute('aria-pressed',String(i===j)));
      blocks.forEach((block,j)=>{block.hidden=i!==j;});
    }));
    const control=panel.querySelector('.copy');
    control.addEventListener('click',()=>copy(control.querySelector('span'),blocks[current].textContent));
  }
  const params=new URLSearchParams(location.search);
  const family={openai:'OpenAI',claude:'Claude',gemini:'Gemini',deepseek:'DeepSeek',grok:'Grok'};
  // Preserve only non-personal selections when switching language.
  const locale=document.querySelector('a.locale');
  const alt=locale && new URL(locale.href);
  const selected=params.get('family');
  if($('chosen') && Object.hasOwn(family,selected)){
    $('chosen').textContent=family[selected]+t(' · Use an enabled chat model ID from this family.',' · 请填入该系列中已启用的对话模型 ID。');
    $('chosen').hidden=false;
    if (alt) alt.searchParams.set('family',selected);
  }
  if($('search')){
    const rows=[...document.querySelectorAll('.provider')];
    $('search').addEventListener('input',()=>{
      const q=$('search').value.toLowerCase().trim();
      rows.forEach(r=>{r.hidden=!(r.dataset.vendor+' '+r.textContent).toLowerCase().includes(q);});
      $('empty').hidden=rows.some(r=>!r.hidden);
    });
  }
  const form=$('cost-form');
  if(form){
    const price=()=>{
      const f=Object.fromEntries(new FormData(form));
      const error=$('cost-error');
      const bad=!form.checkValidity();
      const cache=Number(f.cached)>Number(f.input);
      error.hidden=!(bad||cache);
      if(!error.hidden){
        error.textContent=bad?t('Check the number and precision of each input.','请输入有效数量和单价，最多保留六位费率小数。'):t('Cached input cannot exceed total input.','缓存命中量不能超过总输入。');
        $('cost-result').textContent='—';
        return;
      }
      const rate=s=>BigInt(Math.round(Number(s)*1e6));
      const total=BigInt(Number(f.input)-Number(f.cached))*rate(f.inputRate)
        +BigInt(Number(f.cached))*rate(f.cachedRate)+BigInt(Number(f.output))*rate(f.outputRate);
      const micros=(total+500000n)/1000000n;
      $('cost-result').textContent=total>0n && !micros ? '< $0.000001':'$'+(micros/1000000n)+'.'+String(micros%1000000n).padStart(6,'0');
    };
    form.addEventListener('input',price);
    form.addEventListener('reset',()=>setTimeout(price,0));
    form.addEventListener('submit',e=>e.preventDefault());
    price();
  }
  const gpu=$('gpu-form');
  if(gpu){
    const update=()=>{
      const f=new FormData(gpu);
      $('gpu-result').textContent=gpu.checkValidity()?Number(f.get('count')*f.get('hours')).toLocaleString(lang):'—';
    };
    gpu.addEventListener('input',update);
    update();
  }
  const mail=$('contact-form');
  if(mail){
    const field=name=>mail.elements.namedItem(name);
    if(['api','gpu','billing'].includes(params.get('topic'))){
      field('topic').value=params.get('topic');
      if(alt) alt.searchParams.set('topic',field('topic').value);
    }
    const count=Number(params.get('count')),hours=Number(params.get('hours')),model=params.get('gpu');
    if(field('topic').value==='gpu'&&['H100','A100','H200'].includes(model)&& Number.isInteger(count)&&count>0&&count<=100000&&Number.isInteger(hours)&&hours>0&&hours<=87600){
      if(alt) for(const [k,v] of Object.entries({count,hours,gpu:model}))alt.searchParams.set(k,v);
      field('message').value=t('Please quote','请报价')+' '+count+' × '+model+' · '+hours+t(' hours each',' 小时/卡')+' · '+(hours*count)+t(' GPU hours',' 卡时');
    }
    let body='';
    mail.addEventListener('input',()=>{
      $('draft').hidden=true;
      field('message').setCustomValidity('');
    });
    mail.addEventListener('submit',e=>{
      e.preventDefault();
      const msg=field('message').value.trim();
      if(!msg){ field('message').setCustomValidity(t('Add a message.','请填写需求。')); field('message').reportValidity(); return; }
      const subject='BurnCloud / '+field('topic').selectedOptions[0].textContent;
      body=subject+'\n'+field('email').value.trim()+'\n\n'+msg;
      $('mailto').href='mailto:contact@burncloud.com?subject='+encodeURIComponent(subject)+'&body='+encodeURIComponent(body);
      $('draft').hidden=false;
      $('mailto').focus();
    });
    $('copy-message').addEventListener('click',()=>copy($('copy-message'),body));
  }
  if(alt){
    if(['#pricing','#errors','#faq','#capacity'].includes(location.hash) ||
       Object.hasOwn(family,location.hash.slice(1)))alt.hash=location.hash;
    locale.href=alt.href;
  }
})();
