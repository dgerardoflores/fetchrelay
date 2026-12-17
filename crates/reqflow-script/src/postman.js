(() => {
  const input = JSON.parse(__input);
  const env = new Map(input.env);
  const local = new Map(input.locals);
  const globals = new Map(input.globals);
  const collection = new Map(input.collection);
  const data = new Map(input.data);
  const effects = [];
  const pending = new Map();
  let pendingTests = 0;
  globalThis.__scriptDone = false;
  globalThis.__scriptError = null;
  globalThis.__completeRequest = ({id, result}) => {
    const entry = pending.get(id);
    if (!entry) return;
    pending.delete(id);
    if (result.error) entry.reject(Error(result.error));
    else entry.resolve(responseObject(result));
  };
  globalThis.__pendingCount = () => pending.size + pendingTests;
  const reportError = e => { globalThis.__scriptError = String(e && (e.stack || e.message) || e); };
  function responseObject(r) {
    const h = new Map(Object.entries(r.headers || {}).map(([k,v])=>[k.toLowerCase(),v]));
    return {
      code:r.code, status:r.status, responseTime:r.responseTime,
      text:()=>r.body, json:()=>JSON.parse(r.body),
      headers:{get:k=>h.get(String(k).toLowerCase()), has:k=>h.has(String(k).toLowerCase()), toObject:()=>Object.fromEntries(h)}
    };
  }
  function sendRequest(config, callback) {
    const id = __startRequest(JSON.stringify(replace(config)));
    if (id < 0) return Promise.reject(Error('Script request limit exceeded'));
    const promise = new Promise((resolve,reject)=>pending.set(id,{resolve,reject}));
    if (typeof callback === 'function') {
      promise.then(r=>callback(null,r), e=>callback(e,null)).catch(reportError);
    }
    return promise;
  }
  const headers = new Map(input.headers.map(([k,v]) => [k.toLowerCase(), v]));
  const requestHeaderMap = new Map(input.requestHeaders.map(([k,v]) => [k.toLowerCase(), v]));
  const stringify = v => typeof v === 'string' ? v : JSON.stringify(v) ?? String(v);
  const set = (scope, kind, k, v) => {
    k = String(k); v = stringify(v);
    scope.set(k, v); effects.push({kind, name:k, value:v});
  };
  const unset = (scope, kind, k) => {
    k = String(k); scope.delete(k); effects.push({kind, name:k});
  };
  const scope = (map, setKind, unsetKind) => ({
    get: k => map.get(String(k)),
    has: k => map.has(String(k)),
    set: (k,v) => set(map,setKind,k,v),
    unset: k => unset(map,unsetKind,k),
    clear: () => { for (const k of [...map.keys()]) unset(map,unsetKind,k); },
    toObject: () => Object.fromEntries(map),
    replaceIn: s => replace(s, k => map.has(k) ? map.get(k) : dynamic(k))
  });
  const dynamic = k => {
    switch(k) {
      case '$timestamp': return String(Math.floor(Date.now()/1000));
      case '$isoTimestamp': return new Date().toISOString();
      case '$randomInt': return String(Math.floor(Math.random()*1001));
      case '$guid': case '$randomUUID': {
        let t = Date.now();
        return 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, c => {
          const r = (t + Math.random()*16)%16|0; t = Math.floor(t/16);
          return (c === 'x' ? r : (r&3)|8).toString(16);
        });
      }
      default: return undefined;
    }
  };
  const get = k => {
    for (const map of [local, data, env, collection, globals]) if (map.has(k)) return map.get(k);
    return dynamic(k);
  };
  function replace(s, resolve = get) {
    if (Array.isArray(s)) return s.map(v => replace(v, resolve));
    if (s && typeof s === 'object') return Object.fromEntries(Object.entries(s).map(([k,v])=>[k,replace(v,resolve)]));
    if (typeof s !== 'string') return s;
    return s.replace(/\{\{([^{}]+)\}\}/g, (all,k) => resolve(k.trim()) ?? all);
  }
  const variables = {
    get: k => get(String(k)),
    has: k => get(String(k)) !== undefined,
    set: (k,v) => set(local,'local_set',k,v),
    unset: k => unset(local,'local_unset',k),
    toObject: () => Object.fromEntries([...globals, ...collection, ...env, ...data, ...local]),
    replaceIn: s => replace(s)
  };
  const headerApi = {
    get: k => headers.get(String(k).toLowerCase()),
    has: k => headers.has(String(k).toLowerCase()),
    toObject: () => Object.fromEntries(headers)
  };
  const requestHeaders = {
    get: k => requestHeaderMap.get(String(k).toLowerCase()),
    has: k => requestHeaderMap.has(String(k).toLowerCase()),
    toObject: () => Object.fromEntries(requestHeaderMap),
    upsert: h => {
      if (!h || h.key == null) throw Error('Expected a header with key and value');
      const key = String(h.key), value = stringify(h.value);
      requestHeaderMap.set(key.toLowerCase(), value);
      effects.push({kind:'header', name:key, value});
    },
    add(h) { this.upsert(h); }
  };
  const fail = msg => { throw Error(msg || 'Assertion failed'); };
  const expect = globalThis.chai.expect;
  const pm = {
    sendRequest,
    globals: scope(globals,'global_set','global_unset'),
    collectionVariables: {
      ...scope(collection,'collection_set','collection_unset'),
      set(k,v) {
        if (!input.collectionAvailable) throw Error('No collection is associated with this request');
        set(collection,'collection_set',k,v);
      }
    },
    environment: {
      ...scope(env,'env_set','env_unset'),
      set(k,v) {
        if (!input.envAvailable) throw Error('Select an environment before setting environment variables');
        set(env,'env_set',k,v);
      }
    },
    variables,
    iterationData: {get:k=>data.get(String(k)), has:k=>data.has(String(k)), toObject:()=>Object.fromEntries(data)},
    expect,
    test(name, fn) {
      const pass = () => effects.push({kind:'test',name:String(name),passed:true});
      const failTest = e => effects.push({kind:'test',name:String(name)+': '+String(e && e.message || e),passed:false});
      try {
        const result = fn.length ? new Promise((resolve,reject)=>fn(err=>err ? reject(err) : resolve())) : fn();
        if (result && typeof result.then === 'function') {
          pendingTests++;
          Promise.resolve(result).then(pass,failTest).finally(()=>pendingTests--);
        } else pass();
      } catch (e) { failTest(e); }
    },
    request: {url:input.url, headers:requestHeaders, body:{raw:input.body, update(v) {
      const body = typeof v === 'string' ? v : v && v.raw;
      if (typeof body !== 'string') throw Error('Only raw request bodies are supported');
      this.raw=body; effects.push({kind:'body',value:body});
    }}}
  };
  if (input.response) {
    pm.response = {
      code:input.response.status,
      text:()=>input.response.body,
      json:()=>JSON.parse(input.response.body),
      headers:headerApi,
      to:{
        have:{
          status(n) { if(input.response.status!==n) fail('Expected status '+n+', got '+input.response.status); },
          header(k) { if (!headers.has(String(k).toLowerCase())) fail('Missing header '+k); },
          jsonBody() { try { JSON.parse(input.response.body); } catch (_) { fail('Expected JSON response'); } }
        },
        be:{get json() { try { JSON.parse(input.response.body); } catch (_) { fail('Expected JSON response'); } return true; }}
      }
    };
  }
  const console = Object.fromEntries(['log','info','warn','error','debug'].map(k=>[k,(...args)=>effects.push({kind:'log',value:args.map(stringify).join(' ')})]));
  Object.assign(globalThis,{pm,console,__effects:effects});
})();
