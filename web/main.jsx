import React, {useEffect, useState} from 'react';
import {createRoot} from 'react-dom/client';
import {invoke} from '@tauri-apps/api/core';
import './style.css';
import {translate, translateError} from './i18n.js';

const methods = ['GET','POST','PUT','PATCH','DELETE','HEAD','OPTIONS'];
const methodEnum = m => m[0]+m.slice(1).toLowerCase();
const raw = ['Json','Text','Xml','Html','JavaScript'];
const modes = [['None','none'],['Multipart','form-data'],['UrlEncoded','x-www-form-urlencoded'],['Json','raw'],['Binary','binary'],['GraphQL','GraphQL']];
const id = () => crypto.randomUUID?.() || Array.from(crypto.getRandomValues(new Uint8Array(16)), n=>n.toString(16).padStart(2,'0')).join('');
const blank = () => ({id:id(),key:'',value:'',enabled:true});
function Glyph({name}) {
  const paths = {
    folder:'M3 6h7l2 2h9v11H3z', history:'M3 12a9 9 0 1 0 3-7M3 4v6h6M12 7v5l4 2',
    layers:'m3 8 9-5 9 5-9 5z M3 12l9 5 9-5 M3 16l9 5 9-5',
    plus:'M12 5v14M5 12h14', down:'m6 9 6 6 6-6', right:'m9 6 6 6-6 6',
    close:'m6 6 12 12M18 6 6 18', search:'M16 16l5 5M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0'
  };
  return <svg className="glyph" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round"><path d={paths[name]}/></svg>;
}
// Panel resizing adapted from ApiArk's MIT-licensed PanelDivider.
// See third-party-notices/ApiArk.txt.
function PanelDivider({layout,ratio,onRatio,t}) {
  const horizontal=layout==='side';
  const drag=React.useRef(null);
  function move(e) {
    if(!drag.current)return;
    const r=drag.current;
    const value=horizontal?(e.clientX-r.left)/r.width:(e.clientY-r.top)/r.height;
    onRatio(Math.max(.25,Math.min(.75,value)));
  }
  return <div className="panelDivider" role="separator" tabIndex={0}
    aria-label={t('resizePanels')} aria-orientation={horizontal?'vertical':'horizontal'}
    aria-valuemin={25} aria-valuemax={75} aria-valuenow={Math.round(ratio*100)}
    onPointerDown={e=>{drag.current=e.currentTarget.parentElement.getBoundingClientRect();e.currentTarget.setPointerCapture(e.pointerId)}}
    onPointerMove={move} onPointerUp={()=>{drag.current=null}} onPointerCancel={()=>{drag.current=null}}
    onDoubleClick={()=>onRatio(.5)}
    onKeyDown={e=>{if(['ArrowLeft','ArrowUp','ArrowRight','ArrowDown'].includes(e.key)){
      e.preventDefault();onRatio(Math.max(.25,Math.min(.75,ratio+(['ArrowLeft','ArrowUp'].includes(e.key)?-.05:.05))));
    }}}/>;
}
function Highlight({text}) {
  const tokens=String(text).split(/("(?:\\.|[^"\\])*"|\b(?:true|false|null)\b|-?\b\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)/g);
  return <div className="highlight">{tokens.map((t,i)=>{
    let kind='';
    if(t.startsWith('"'))kind=/^\s*:/.test(tokens[i+1]||'')?'jsonKey':'jsonString';
    else if(/^(true|false|null|-?\d)/.test(t))kind='jsonNumber';
    return <span key={i} className={kind}>{t}</span>;
  })}</div>;
}
function CodeEditor({value='',onChange,placeholder=''}) {
  const gutter=React.useRef(null);
  return <div className="codeEditor"><div className="gutter" ref={gutter} aria-hidden="true">{Array.from({length:value.split('\n').length},(_,i)=><div key={i}>{i+1}</div>)}</div>
    <textarea spellCheck={false} placeholder={placeholder} value={value} onChange={e=>onChange(e.target.value)} onScroll={e=>{if(gutter.current)gutter.current.scrollTop=e.target.scrollTop}}/></div>;
}
function readFile(file,done) {
  if(!file)return;
  const reader=new FileReader();
  reader.onload=()=>done({file_name:file.name,file_data:String(reader.result).split(',')[1]||'',mime_type:file.type||'application/octet-stream'});
  reader.readAsDataURL(file);
}
function urlParams(url,existing=[]) {
  const q=url.split('#')[0].split('?').slice(1).join('?');
  const decode=s=>{try{return decodeURIComponent(s.replace(/\+/g,' '))}catch{return s}};
  return [...q.split('&').filter(Boolean).map(pair=>{const [k,...v]=pair.split('=');return {...blank(),key:decode(k),value:decode(v.join('='))}}),
    ...existing.filter(r=>!r.enabled&&r.key)];
}
function paramsUrl(url,rows) {
  const hash=url.indexOf('#'), fragment=hash<0?'':url.slice(hash), base=(hash<0?url:url.slice(0,hash)).split('?')[0];
  const enc=s=>encodeURIComponent(s).replace(/%7B/gi,'{').replace(/%7D/gi,'}');
  const q=rows.filter(r=>r.enabled&&(r.key||r.value)).map(r=>enc(r.key)+(r.value?'='+enc(r.value):'')).join('&');
  return base+(q?'?'+q:'')+fragment;
}
// Row layout adapted from Gostman's MIT-licensed KeyValueEditor.
// See third-party-notices/Gostman.txt.
function Table({rows=[], onChange, form=false, t}) {
  const [bulk,setBulk]=useState(false);
  function change(i, patch) {
    const next=rows.map(r=>({...r}));
    if(i===next.length)next.push({...blank(),...(form?{description:'',field_type:'Text',file_name:null,file_data:null,mime_type:null}:{})});
    next[i]={...next[i],...patch};onChange(next);
  }
  return <div className="pairEditor">
    <div className="tableTools"><button onClick={()=>setBulk(!bulk)}>{t(bulk?'tableView':'bulkEdit')}</button></div>
    {bulk?<textarea className="code bulk" value={rows.map(r=>r.key+': '+r.value).join('\n')} onChange={e=>onChange(e.target.value.split('\n').filter(Boolean).map(line=>{const [key,...v]=line.split(':');return {...blank(),key:key.trim(),value:v.join(':').trim(),...(form?{description:'',field_type:'Text',file_name:null,file_data:null,mime_type:null}:{})}}))}/>
    :<div className={'pairRows '+(form?'typed':'')}>
      <div className="pairRow pairHead"><span/><span>{t('key')}</span>{form&&<span>{t('type')}</span>}<span>{t('value')}</span><span/></div>
      {[...rows,null].map((r,i)=><div key={r?.id||'new'} className={'pairRow '+(!r?'draft':!r.enabled?'inactive':'')} role="group">
        <span>{r&&<input type="checkbox" aria-label={t('key')} checked={r.enabled} onChange={e=>change(i,{enabled:e.target.checked})}/>}</span>
        <input aria-label={t('key')} placeholder={t('addKey')} value={r?.key||''} onChange={e=>change(i,{key:e.target.value})}/>
        {form&&<select aria-label={t('type')} value={r?.field_type||'Text'} onChange={e=>change(i,{field_type:e.target.value})}><option value="Text">{t('text')}</option><option value="File">{t('file')}</option></select>}
        {form&&r?.field_type==='File'?<div className="fileCell"><input type="file" onChange={e=>readFile(e.target.files[0],f=>change(i,f))}/>{r.file_name&&<small>{r.file_name}</small>}</div>:
          <input aria-label={t('value')} placeholder={t('value')} value={r?.value||''} onChange={e=>change(i,{value:e.target.value})}/>}
        {r&&<button className="removePair" aria-label={t('deleteRow')} onClick={()=>onChange(rows.filter((_,j)=>j!==i))}>×</button>}
      </div>)}
    </div>}
  </div>;
}
function App(){
  const [locale,setLocale]=useState(()=>localStorage.getItem('fetchrelay.locale')==='en'?'en':'es');
  const t=key=>translate(locale,key);
  useEffect(()=>{document.documentElement.lang=locale;localStorage.setItem('fetchrelay.locale',locale)},[locale]);
  const [ws,setWs]=useState({collections:[],groups:[],requests:[],environments:[],globals:[]});
  const [tabs,setTabs]=useState([]), [active,setActive]=useState(''), [section,setSection]=useState('Parámetros');
  const [expanded,setExpanded]=useState({}), [filter,setFilter]=useState(''), [response,setResponse]=useState(null);
  const [error,setError]=useState(''), [busy,setBusy]=useState(false), [modal,setModal]=useState(''), [name,setName]=useState(''), [collection,setCollection]=useState('');
  const [varScope,setVarScope]=useState('globals'), [varRows,setVarRows]=useState([]);
  const [layout,setLayout]=useState(()=>localStorage.getItem('fetchrelay.layout')||'side');
  const [ratio,setRatio]=useState(()=>Number(localStorage.getItem('fetchrelay.ratio'))||.45);
  useEffect(()=>{localStorage.setItem('fetchrelay.layout',layout);localStorage.setItem('fetchrelay.ratio',String(ratio))},[layout,ratio]);
  const [responses,setResponses]=useState({}), [responseTab,setResponseTab]=useState('Body');
  const tab=tabs.find(t=>t.id===active);
  async function call(cmd,args){try {setError('');return await invoke(cmd,args)}catch(e){setError(translateError(locale,e));throw e}}
  async function refresh(){const data=await call('workspace');setWs(data);return data}
  useEffect(()=>{refresh().then(data=>{
    const last=data.requests.find(r=>r.id===localStorage.getItem('fetchrelay.activeRequest'));
    if(last)open(last);else openNew('');
  }).catch(()=>{});},[]);
  useEffect(()=>{if(ws.requests.some(r=>r.id===active))localStorage.setItem('fetchrelay.activeRequest',active)},[active,ws.requests]);
  async function openNew(cid){const t=await call('new_request',{collectionId:cid});setTabs(v=>[...v,t]);setActive(t.id);setSection('Parámetros');}
  function open(t){if(!tabs.some(x=>x.id===t.id))setTabs(v=>[...v,structuredClone(t)]);setActive(t.id);setSection('Parámetros');}
  function update(p){setTabs(v=>v.map(t=>t.id===active?{...t,...p}:t));}
  function close(t){const next=tabs.filter(x=>x.id!==t.id);setTabs(next);if(active===t.id)setActive(next.at(-1)?.id||'');}
  async function send(){if(!tab||busy)return;const id=tab.id;setBusy(true);setResponse(null);try{const r=await call('send_request',{request:tab});setResponses(v=>({...v,[id]:r}));setResponseTab('Body');}catch{}finally{setBusy(false)}}
  async function save(){if(!tab)return;if(!ws.requests.some(r=>r.id===tab.id)){setName(tab.name==='New Request'?t('newRequest'):tab.name);setCollection(tab.collection_id||ws.collections[0]?.id||'');setModal('save');return;}try{await call('save_request',{request:tab});await refresh();}catch{}}
  async function confirm(){try{
    if(modal==='collection'){await call('create_collection',{name});await refresh();}
    if(modal==='save'&&tab){const updated={...tab,name,collection_id:collection};await call('save_request',{request:updated});update(updated);await refresh();}
    setModal('');setName('');
  }catch{}}
  function editVars(scope) {
    const pairs=scope==='globals'?ws.globals:scope.startsWith('env:')?(ws.environments.find(e=>e.id===scope.slice(4))?.variables||{}):ws.collections.find(c=>c.id===scope)?.variables||[];
    const entries=Array.isArray(pairs)?pairs:Object.entries(pairs);
    setVarRows(entries.map(([key,value])=>({...blank(),key,value})));setVarScope(scope);setModal('variables');
  }
  async function saveVars() {
    const pairs=varRows.filter(r=>r.key).map(r=>[r.key,r.value]);
    try {
      if(varScope.startsWith('env:')) {
        const env=ws.environments.find(e=>e.id===varScope.slice(4)); if(!env)return;
        await call('save_environment',{environment:{...env,variables:Object.fromEntries(pairs)}});
      } else await call('save_variables',{globals:varScope==='globals'?pairs:null,collectionId:varScope==='globals'?null:varScope,variables:pairs});
      await refresh();setModal('');
    }catch{}
  }
  async function createEnv() {
    try{await call('save_environment',{environment:{id:id(),name:name.trim(),variables:{},is_active:false}});await refresh();setName('');setModal('env');}catch{}
  }
  async function environment(e){try{await call('select_environment',{id:e.target.value||null});await refresh()}catch{}}
  useEffect(()=>{function key(e){if((e.metaKey||e.ctrlKey)&&e.key==='Enter'){e.preventDefault();send()}if((e.metaKey||e.ctrlKey)&&e.key.toLowerCase()==='s'){e.preventDefault();save()}if(e.key==='Escape')setModal('')} window.addEventListener('keydown',key);return()=>window.removeEventListener('keydown',key)});
  const result=responses[active];
  function tree(cid,parent,depth){
    const groups=ws.groups.filter(g=>g.parent_id===(parent||cid) && g.parent_is_collection===(parent===null));
    const requests=ws.requests.filter(r=>r.collection_id===cid && (r.group_id||null)===parent && r.name.toLowerCase().includes(filter.toLowerCase()));
    return <>{groups.map(g=><React.Fragment key={g.id}><button className="treeRow" style={{paddingLeft:12+depth*16}} onClick={()=>setExpanded(v=>({...v,[g.id]:!v[g.id]}))}><Glyph name={expanded[g.id]?'down':'right'}/><Glyph name="folder"/>{g.name}</button>{expanded[g.id]&&tree(cid,g.id,depth+1)}</React.Fragment>)}
    {requests.map(r=><button key={r.id} className={'treeRow '+(active===r.id?'selected':'')} style={{paddingLeft:28+depth*16}} onClick={()=>open(r)}><span className={'method '+r.method.toLowerCase()}>{r.method.toUpperCase()}</span><span className="truncate">{r.name}</span></button>)}</>;
  }
  function collectionTree(c){return <React.Fragment key={c.id}><button className="treeRow collection" onClick={()=>setExpanded(v=>({...v,[c.id]:!v[c.id]}))}><Glyph name={expanded[c.id]?'down':'right'}/><span className="truncate">{c.name}</span></button>{expanded[c.id]&&tree(c.id,null,1)}</React.Fragment>}
  const sections=[['Parámetros','params'],['Encabezados','headers'],['Cuerpo','body'],['Autorización','auth'],['Scripts','scripts']];
  const requestName=r=>r.name==='New Request'&&!ws.requests.some(x=>x.id===r.id)?t('newRequest'):r.name;
  return <div className="shell">
    <header><div className="brand"><img src="/fetchrelay-web-icon.png"/>FetchRelay</div><div className="headerTitle">API Workspace</div></header>
    <div className="workspace">
      <nav className="rail"><button className="railActive" title={t('collections')}><Glyph name="folder"/></button><button title={t('environments')} onClick={()=>setModal('env')}><Glyph name="layers"/></button><button title={t('globals')} onClick={()=>editVars('globals')}><span>◇</span></button></nav>
      <aside><div className="sideHead"><strong>{t('collections')}</strong><button className="outline" aria-label={t('newCollection')} title={t('newCollection')} onClick={()=>{setModal('collection');setName('')}}><Glyph name="plus"/></button></div>
        <div className="filter"><Glyph name="search"/><input placeholder={t('searchCollections')} value={filter} onChange={e=>setFilter(e.target.value)}/></div>
        <div className="tree">{ws.collections.map(collectionTree)}</div>
      </aside>
      <main>{ws.readOnly&&<div className="readOnly">{t('readOnly')}</div>}<div className="tabStrip"><div className="openTabs">{tabs.map(item=><div key={item.id} className={'openTab '+(active===item.id?'current':'')}><button onClick={()=>setActive(item.id)}><span className={'method '+item.method.toLowerCase()}>{item.method.toUpperCase()}</span> {requestName(item)}</button><button aria-label={t('close')} onClick={()=>close(item)}>×</button></div>)}
        <button className="plus" onClick={()=>openNew(tab?.collection_id||'')}><Glyph name="plus"/></button></div>
        <select aria-label={t('language')} className="languageSelect" value={locale} onChange={e=>setLocale(e.target.value)}><option value="es">Español</option><option value="en">English</option></select><select className="envSelect" value={ws.environments.find(e=>e.is_active)?.id||''} onChange={environment}><option value="">{t('noEnvironment')}</option>{ws.environments.map(e=><option key={e.id} value={e.id}>{e.name}</option>)}</select></div>
        {tab?<><div className="urlBar"><div className="urlInput"><select className={'method '+tab.method.toLowerCase()} value={tab.method} onChange={e=>update({method:e.target.value})}>{methods.map(m=><option key={m} value={methodEnum(m)}>{m}</option>)}</select>
          <input className="url" placeholder={t('urlPlaceholder')} value={tab.url} onChange={e=>update({url:e.target.value,params:urlParams(e.target.value,tab.params)})} onKeyDown={e=>{if(e.key==='Enter')send()}}/></div>
          <button className="send" disabled={busy||!tab.url.trim()} onClick={send}>{t(busy?'sending':'send')}</button><button className="outline" onClick={save}>{t('save')}</button></div>
          <div className={"editorWorkspace "+layout} style={{"--ratio":ratio*100+"%"}}><div className="requestColumn"><div className="sections">{sections.map(([s,k])=><button key={s} className={section===s?'active':''} onClick={()=>setSection(s)} >{t(k)}{s==='Encabezados'&&tab.headers.filter(h=>h.key).length>0&&<small> {tab.headers.filter(h=>h.key).length}</small>}</button>)}<button className="layoutToggle" title={t('changeLayout')} aria-label={t('changeLayout')} onClick={()=>{setLayout(layout==='side'?'stack':'side');setRatio(.5)}}>⇄</button></div>
          <div className="requestPane">
          {section==='Parámetros'&&<Table t={t} key={'p'+tab.id} rows={tab.params} onChange={params=>update({params,url:paramsUrl(tab.url,params)})}/>}
          {section==='Encabezados'&&<Table t={t} key={'h'+tab.id} rows={tab.headers} onChange={headers=>update({headers})}/>}
          {section==='Cuerpo'&&<><div className="modes">{modes.map(([v,label])=><label key={v}><input type="radio" checked={tab.body_type===v||(v==='Json'&&raw.includes(tab.body_type))} onChange={()=>update({body_type:v})}/>{({None:t('none'),Json:t('raw'),Binary:t('binary')}[v]||label)}</label>)}
            {raw.includes(tab.body_type)&&<select value={tab.body_type} onChange={e=>update({body_type:e.target.value})}>{raw.map(v=><option key={v}>{v}</option>)}</select>}</div>
            {raw.includes(tab.body_type)&&<CodeEditor value={tab.body} onChange={body=>update({body})}/>}
            {['Multipart','FormData','UrlEncoded'].includes(tab.body_type)&&<Table t={t} key={'f'+tab.id} form rows={tab.form_data_fields} onChange={form_data_fields=>update({form_data_fields})}/>}
            {tab.body_type==='GraphQL'&&<div className="scripts"><label>{t('query')}<textarea className="code" value={tab.body} onChange={e=>update({body:e.target.value})}/></label><label>{t('variables')}<textarea className="code" value={tab.graphql_variables} onChange={e=>update({graphql_variables:e.target.value})}/></label></div>}
            {tab.body_type==='Binary'&&<div className="auth"><input type="file" onChange={e=>readFile(e.target.files[0],f=>update({body:f.file_data}))}/>{tab.body&&<small>{t('fileLoaded')}</small>}</div>}</>}
          {section==='Autorización'&&<div className="auth"><label>{t('type')} <select value={tab.auth_type} onChange={e=>update({auth_type:e.target.value})}>{['None','Basic','Bearer','ApiKey','JwtUser','Cookie'].map(v=><option key={v} value={v}>{({None:t('none'),Basic:t('basic'),Bearer:t('bearer'),ApiKey:t('apiKey'),JwtUser:t('jwt'),Cookie:t('cookie')}[v])}</option>)}</select></label>
            {({Basic:['basic_user','basic_pass'],Bearer:['bearer_token'],ApiKey:['api_key_name','api_key_value'],JwtUser:['jwt_secret','jwt_subject'],Cookie:['cookie_string']}[tab.auth_type]||[]).map(k=><label key={k}>{t(({basic_user:'user',basic_pass:'password',bearer_token:'token',api_key_name:'keyName',api_key_value:'keyValue',jwt_secret:'secret',jwt_subject:'subject',cookie_string:'cookieValue'})[k])}<input type={/pass|secret|token|value/.test(k)?'password':'text'} value={tab[k]||''} onChange={e=>update({[k]:e.target.value})}/></label>)}</div>}
          {section==='Scripts'&&<div className="scripts"><label>{t('preRequest')}<CodeEditor value={tab.pre_request_script} onChange={pre_request_script=>update({pre_request_script})}/></label><label>{t('testScript')}<CodeEditor value={tab.test_script} onChange={test_script=>update({test_script})}/></label></div>}
          </div>
          </div><PanelDivider t={t} layout={layout} ratio={ratio} onRatio={setRatio}/><div className="responseColumn"><div className="responseHead"><strong>{t('response')}</strong>{result?.response&&<span className={result.response.status>=400?'bad':'good'}>{result.response.status} {result.response.status_text} <small>{result.response.duration_ms} ms · {result.response.body_size} B</small></span>}</div>
          {result?<><div className="sections responseSections">{['Body','Headers','Tests'].map(s=><button key={s} className={responseTab===s?'active':''} onClick={()=>setResponseTab(s)}>{t(({Body:'responseBody',Headers:'responseHeaders',Tests:'tests'})[s])}</button>)}</div>
            <div className="responseBody">{result.scriptError||result.response?.error?<p className="bad">{result.scriptError||result.response.error}</p>:responseTab==='Tests'?result.tests.map((t,i)=><p key={i}>{t.passed?'✓':'✗'} {t.name}</p>):<Highlight text={responseTab==='Headers'?JSON.stringify(result.response?.headers,null,2):pretty(result.response?.body||'')}/>}</div></>:<div className="empty">{t('noResponse')}</div>}
          </div></div></>:<div className="empty"><button className="outline" onClick={()=>openNew('')}>{t('newRequest')}</button></div>}
      </main>
    </div>
    {error&&<div className="toast" onClick={()=>setError('')}>{error} ×</div>}
    {modal&&<div className="overlay"><div className="dialog"><h3>{t(({collection:'newCollection',save:'saveRequest',variables:'variables',env:'environments'})[modal])}</h3>
      {modal==='env'?<>{ws.environments.map(e=><div className="actions" key={e.id}><span>{e.name}{e.is_active?' · '+t('active'):''}</span><button className="outline" onClick={async()=>{editVars('env:'+e.id)}}>{t('edit')}</button></div>)}
        <input placeholder={t('environmentName')} value={name} onChange={e=>setName(e.target.value)}/><button className="outline" disabled={!name.trim()} onClick={createEnv}>{t('createEnvironment')}</button></>
        :modal==='variables'?<><select value={varScope} onChange={e=>editVars(e.target.value)}><option value="globals">{t('globalScope')}</option>{ws.environments.map(e=><option key={e.id} value={'env:'+e.id}>{t('environmentScope')} · {e.name}</option>)}{ws.collections.map(c=><option key={c.id} value={c.id}>{c.name}</option>)}</select><Table t={t} rows={varRows} onChange={setVarRows}/></>
        :<input autoFocus placeholder={t('name')} value={name} onChange={e=>setName(e.target.value)}/>}
      {modal==='save'&&<select value={collection} onChange={e=>setCollection(e.target.value)}><option value="">{t('selectCollection')}</option>{ws.collections.map(c=><option key={c.id} value={c.id}>{c.name}</option>)}</select>}
      <div className="actions"><button className="outline" onClick={()=>setModal('')}>{t('close')}</button>{modal==='variables'?<button className="send" onClick={saveVars}>{t('save')}</button>:modal!=='env'&&<button className="send" disabled={!name.trim()||(modal==='save'&&!collection)} onClick={confirm}>{t('save')}</button>}</div></div></div>}
  </div>;
}
function pretty(s){try{return JSON.stringify(JSON.parse(s),null,2)}catch{return s}}
createRoot(document.getElementById('root')).render(<App/>);
