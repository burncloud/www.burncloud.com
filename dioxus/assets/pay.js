/* PaymentIntent and paid status are server-owned. No payment key in this page. */
(() => {
  'use strict';
  const $ = id => document.getElementById('pay-' + id);
  const tr = (en,zh) => document.documentElement.lang.startsWith('zh') ? zh : en;
  const ticket = location.hash;
  if (ticket || location.search) history.replaceState(null, '', location.pathname);
  const tokenMatch = /^#token=([a-f0-9]{64})$/.exec(ticket);
  const statuses = {
    issued: tr('Awaiting payment','待支付'),
    pending: tr('Awaiting confirmation','待确认'),
    succeeded: tr('Payment confirmed','已确认付款'),
    review: tr('Under review','人工核对中'),
    expired: tr('Order expired','订单已过期'),
    cancelled: tr('Order cancelled','订单已取消')
  };
  const missing = tr('Use the secure link in your order email. Already opened it? Check the original tab or contact billing support before paying.','请使用 BurnCloud 订单邮件中的专属链接。若已打开过，请先在原标签页核对付款状态，或联系账务支持。');
  const mismatch = tr('Another order is active. Check the original tab or contact billing support. Do not pay twice.','订单已切换。请在原标签页核对，或联系账务支持。请勿重复支付。');
  const failure = tr('Unable to verify payment. Check the order status before trying again.','暂时无法确认支付结果。请先刷新订单状态，避免重复付款。');
  const customer = tr('Confirm the amount and currency before continuing to Airwallex.','请核对金额与币种，再前往 Airwallex 付款。');
  let order = null, locked = false, sdkLoad, poll;
  let expected;
  try {
    if (ticket) sessionStorage.removeItem('bc:checkout');
    else expected=sessionStorage.getItem('bc:checkout');
  } catch { /* Order recognition is mandatory before leaving for the provider. */ }
  function say(msg){ $('message').textContent=msg; }
  function mockAllowed(){
    return /^http:\/\/(127\.0\.0\.1|localhost)(:\d+)?$/.test(location.origin);
  }
  async function call(path, token) {
    const headers = {Accept:'application/json'};
    if (order || expected) headers['X-Order-Id']=order?.order_id || expected;
    if(token) headers['Content-Type']='application/json';
    const r = await fetch('/api/pay/'+path, {
      method: path === 'status' ? 'GET' : 'POST',
      body:token ? JSON.stringify({token}) : undefined, headers,
      credentials:'same-origin', redirect:'error', cache:'no-store', mode:'same-origin', referrerPolicy:'same-origin'
    });
    if (!r.ok) {
      if (r.status === 409) {
        const reason = await r.json().catch(() => null);
        if (reason?.error === 'order_conflict') throw new Error('confirm');
      }
      throw new Error(String(r.status));
    }
    const data = await r.json();
    if (!data || typeof data.order_id!=='string' || !/^[A-Za-z0-9][A-Za-z0-9_-]{0,63}$/.test(data.order_id)
        || !Number.isSafeInteger(data.amount_minor) || data.amount_minor < 1
        || data.amount_minor > 99999999 || !['USD','HKD','SGD','AUD','EUR','GBP','CNY','CAD'].includes(data.currency)
        || typeof data.status!=='string' || !Object.hasOwn(statuses,data.status)
        || !['demo','prod','mock'].includes(data.environment)
        || !Number.isSafeInteger(data.expires_at) || (data.environment==='mock' && !mockAllowed())) throw new Error('invalid');
    if(expected && expected!==data.order_id)throw new Error('409');
    if(order && ['order_id','currency','amount_minor','environment'].some(k=>data[k]!==order[k])) throw new Error('409');
    return data;
  }
  function display(data) {
    const {order_id,environment,amount_minor,currency,status,expires_at}=data;
    // The intent's short-lived client secret is never retained in display state.
    order={order_id,environment,amount_minor,currency,status,expires_at};
    $('detail').hidden=false;
    $('order').textContent=order_id;
    $('amount').textContent=currency+' '+Math.floor(amount_minor/100)+'.'+String(amount_minor%100).padStart(2,'0');
    $('env').textContent=({mock:tr('Local simulation','本地模拟'),demo:tr('Sandbox','沙箱'),prod:'Airwallex'})[environment];
    $('state').textContent=statuses[status];
    $('button').textContent=environment==='mock'?tr('Simulate checkout','模拟支付'):tr('Pay with Airwallex','前往 Airwallex 支付');
    $('button').hidden= !['issued','pending'].includes(status) || expires_at*1000 <= Date.now();
    $('refresh').hidden=false;
    if(status==='succeeded')say(tr('The server verified this payment. Keep your order number for reference.','服务端已核验付款。请保留订单号，以便对账。'));
    else if(status==='pending')say(tr('If you already paid, refresh the status. Do not pay twice.','如已付款，请刷新状态，勿重复支付。'));
    else if($('button').hidden)say(tr('Payment is unavailable for this order. Contact us with the order number.','当前订单无法继续付款。请向我们提供订单号以便核查。'));
    else say(environment==='mock'?tr('Local test only. No funds will move.','仅用于本地联调，不会发生真实扣款。'):customer);
  }
  function sdk() {
    if(!sdkLoad) sdkLoad=new Promise((resolve,reject)=>{
      const sc=document.createElement('script');
      sc.src='https://static.airwallex.com/components/sdk/v1/index.js';
      sc.async=true;
      sc.onload=()=>resolve(window.AirwallexComponentsSDK);
      sc.onerror=()=>{sdkLoad=null; reject(new Error('sdk'));};
      document.head.appendChild(sc);
    });
    return sdkLoad;
  }
  async function run(fn) {
    if(locked) return;
    locked=true;
    clearTimeout(poll);
    $('button').disabled=$('refresh').disabled=true;
    try { await fn(); }
    catch(e) {
      $('button').hidden=true;
      const noSession=['401','403','404','410'].includes(e.message);
      const stale=e.message==='409';
      if (noSession || stale) $('detail').hidden=true;
      $('refresh').hidden=noSession || stale || !order;
      if(e.message==='confirm' && order) {
        say(tr('The order status changed. Refresh the status before paying again.','订单状态有变。请先刷新状态，避免重复付款。'));
      } else say(stale?mismatch:(noSession||!order?missing:failure));
    } finally {locked=false; $('button').disabled=$('refresh').disabled=false;}
  }
  function refresh(left=0) {
    return run(async()=>{
      display(await call('status'));
      if(left>0 && order.status==='pending')poll=setTimeout(()=>refresh(left-1),900);
    });
  }
  $('refresh').addEventListener('click',()=>{if(order && !$('refresh').hidden) refresh();});
  $('button').addEventListener('click',()=>run(async()=>{
    if(!order || $('button').hidden || order.expires_at*1000<=Date.now()) return;
    say(tr('Preparing checkout…','正在准备收银台…'));
    const d=await call('checkout');
    display(d);
    if($('button').hidden)return;
    if(d.environment==='mock'){
      display(await call('mock/complete'));
      if(order.status==='pending')poll=setTimeout(()=>refresh(6),400);
      return;
    }
    if(!location.origin.startsWith('https://') || d.success_url!==location.origin+'/pay/' ||
       typeof d.intent_id!=='string' || !d.intent_id || typeof d.client_secret!=='string'||!d.client_secret)throw new Error('invalid');
    sessionStorage.setItem('bc:checkout',order.order_id);
    if(sessionStorage.getItem('bc:checkout')!==order.order_id)throw new Error('storage');
    const sdkApi=await sdk();
    const env=d.environment==='demo'?'sandbox':'prod';
    const {payments}=await sdkApi.init({env,enabledElements:['payments']});
    const options={env,mode:'payment',intent_id:d.intent_id,client_secret:d.client_secret,
       currency:d.currency,successUrl:d.success_url,appearance:{mode:'light',variables:{colorBrand:'#d9410b'}}};
    if(typeof d.country_code==='string' && /^[A-Z]{2}$/.test(d.country_code))options.country_code=d.country_code;
    $('button').hidden=true;
    say(tr('Opening Airwallex…','正在进入 Airwallex…'));
    await payments.redirectToCheckout(options);
  }));
  if(tokenMatch)run(async()=>{
    display(await call('open',tokenMatch[1]));
    try { sessionStorage.setItem('bc:checkout',order.order_id); } catch { /* Checked before redirect. */ }
  });
  else if(ticket)say(missing);
  else refresh(5);
})();
