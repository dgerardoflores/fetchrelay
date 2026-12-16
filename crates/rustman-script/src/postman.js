(() => {
  const input = JSON.parse(__input);
  const env = new Map(input.env);
  const local = new Map(input.locals);
  const effects = [];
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
    replaceIn: s => replace(String(s))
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
  const get = k => local.has(k) ? local.get(k) : env.has(k) ? env.get(k) : dynamic(k);
  function replace(s) {
    return s.replace(/\{\{([^{}]+)\}\}/g, (all,k) => get(k.trim()) ?? all);
  }
  const variables = {
    get: k => get(String(k)),
    has: k => get(String(k)) !== undefined,
    set: (k,v) => set(local,'local_set',k,v),
    unset: k => unset(local,'local_unset',k),
    toObject: () => Object.fromEntries([...env, ...local]),
    replaceIn: s => replace(String(s))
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
  const equal = (a,b) => Object.is(a,b) || (typeof a === 'object' && typeof b === 'object' && JSON.stringify(a) === JSON.stringify(b));
  function expect(actual, message) {
    let negate = false, deep = false;
    const check = (ok, desc) => { if (negate ? ok : !ok) fail(message || ('Expected '+String(actual)+' '+(negate?'not ':'')+desc)); return chain; };
    const chain = {};
    for (const key of ['to','be','been','is','that','which','and','has','have','with','at','of','same','but','does','still','also'])
      Object.defineProperty(chain,key,{get:()=>chain});
    Object.defineProperty(chain,'not',{get:()=>{negate=!negate;return chain;}});
    Object.defineProperty(chain,'deep',{get:()=>{deep=true;return chain;}});
    const predicates = {
      ok:()=>!!actual, true:()=>actual===true, false:()=>actual===false,
      null:()=>actual===null, undefined:()=>actual===undefined,
      exist:()=>actual!==null && actual!==undefined, exists:()=>actual!==null && actual!==undefined,
      empty:()=>actual != null && (typeof actual.length === 'number' ? actual.length===0 : Object.keys(actual).length===0),
      finite:()=>Number.isFinite(actual)
    };
    for (const [k,f] of Object.entries(predicates))
      Object.defineProperty(chain,k,{get:()=>check(f(),k)});
    chain.equal = chain.equals = chain.eq = v => check(deep ? equal(actual,v) : actual===v, 'to equal '+String(v));
    chain.eql = chain.eqls = v => check(equal(actual,v), 'to deeply equal '+String(v));
    chain.above = chain.greaterThan = chain.gt = v => check(actual>v,'to be above '+v);
    chain.below = chain.lessThan = chain.lt = v => check(actual<v,'to be below '+v);
    chain.least = chain.gte = v => check(actual>=v,'to be at least '+v);
    chain.most = chain.lte = v => check(actual<=v,'to be at most '+v);
    chain.include = chain.includes = chain.contain = v => check(actual != null && (typeof actual.includes === 'function' ? actual.includes(v) : v && typeof v === 'object' && Object.keys(v).every(k=>equal(actual[k],v[k]))),'to include '+String(v));
    chain.match = chain.matches = r => check(r.test(actual),'to match '+r);
    chain.a = chain.an = t => check(t==='array' ? Array.isArray(actual) : t==='null' ? actual===null : typeof actual===t,'to be a '+t);
    chain.property = function(k,v) {
      const ok = actual != null && k in Object(actual) && (arguments.length < 2 || equal(actual[k],v));
      return check(ok,'to have property '+k);
    };
    chain.lengthOf = chain.length = n => check(actual != null && actual.length===n,'to have length '+n);
    chain.oneOf = a => check(a.includes(actual),'to be one of '+a);
    return chain;
  }
  const pm = {
    environment: {
      ...scope(env,'env_set','env_unset'),
      set(k,v) {
        if (!input.envAvailable) throw Error('Select an environment before setting environment variables');
        set(env,'env_set',k,v);
      }
    },
    variables,
    iterationData: {get:()=>undefined, has:()=>false, toObject:()=>({})},
    expect,
    test(name, fn) {
      try {
        const result = fn();
        if (result && typeof result.then === 'function') fail('Async tests are not supported');
        effects.push({kind:'test',name:String(name),passed:true});
      }
      catch (e) { effects.push({kind:'test',name:String(name)+': '+String(e.message || e),passed:false}); }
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
