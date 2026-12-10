const $=s=>document.querySelector(s);const $$=s=>[...document.querySelectorAll(s)];
const en=document.documentElement.lang==='en';const root=document.documentElement;
const get=(key,fallback)=>{try{return localStorage.getItem(key)||fallback;}catch{return fallback;}};
const save=(key,value)=>{try{localStorage.setItem(key,value);}catch{}};
$('.theme-toggle')?.addEventListener('click',()=>{root.dataset.theme=root.dataset.theme==='dark'?'light':'dark';save('laymesh-theme',root.dataset.theme);});
const desktopNav=matchMedia('(min-width:1280px)');const desktopToc=matchMedia('(min-width:1024px)');
const menu=$('.menu-toggle');const scrim=$('.mobile-scrim');
function syncNav(){const open=desktopNav.matches?root.dataset.nav!=='closed':document.body.classList.contains('menu-open');menu?.setAttribute('aria-expanded',String(open));scrim.hidden=desktopNav.matches||!open;}
function closeMenu(){document.body.classList.remove('menu-open');syncNav();}
menu?.addEventListener('click',()=>{if(desktopNav.matches){root.dataset.nav=root.dataset.nav==='closed'?'open':'closed';save('laymesh-nav',root.dataset.nav);}else document.body.classList.toggle('menu-open');syncNav();});
scrim?.addEventListener('click',closeMenu);desktopNav.addEventListener('change',closeMenu);$$('.sidebar a').forEach(a=>a.addEventListener('click',closeMenu));syncNav();
const toc=$('.floating-toc');const tocButton=$('.toc-toggle');const tocKey=()=>`laymesh-toc-${desktopToc.matches?'desktop':'small'}`;
function setToc(open,persist=false){root.dataset.toc=open?'open':'closed';tocButton?.setAttribute('aria-expanded',String(open));if(persist)save(tocKey(),root.dataset.toc);}
function initToc(){setToc(get(tocKey(),desktopToc.matches?'open':'closed')==='open');}
tocButton?.addEventListener('click',()=>setToc(root.dataset.toc==='closed',true));desktopToc.addEventListener('change',initToc);initToc();
$$('#page-toc a').forEach(a=>a.addEventListener('click',()=>{if(!desktopToc.matches)setToc(false);}));
const sections=$$('#page-toc a').map(a=>({link:a,heading:document.getElementById(decodeURIComponent(a.hash.slice(1)))})).filter(x=>x.heading);
let scrollPending=false;function trackSection(){scrollPending=false;const active=[...sections].reverse().find(x=>x.heading.getBoundingClientRect().top<=150)||sections[0];for(const item of sections)item.link.setAttribute('aria-current',String(item===active));}
addEventListener('scroll',()=>{if(!scrollPending){scrollPending=true;requestAnimationFrame(trackSection);}},{passive:true});trackSection();
function selectSource(module,tab,updateUrl=true){
 const tabs=[...module.querySelectorAll('.source-files [role=tab]')];
 tab=tab||tabs.find(t=>t.getAttribute('aria-selected')==='true')||tabs[0];
 module.querySelector('.source-files').hidden=tabs.length<2;
 for(const t of tabs){const active=t===tab;t.setAttribute('aria-selected',String(active));t.tabIndex=active?0:-1;document.getElementById(t.getAttribute('aria-controls')).hidden=!active;}
 module.dispatchEvent(new CustomEvent('laymesh:tab'));
 if(updateUrl){const id=tab.getAttribute('aria-controls');history.replaceState(null,'','#'+id);if(langLink)langLink.href=languageBase+location.hash;}
}
$$('.source-files [role=tab]').forEach(tab=>{
 tab.addEventListener('click',()=>selectSource(tab.closest('.example-module'),tab));
 tab.addEventListener('keydown',e=>{const tabs=[...tab.parentElement.querySelectorAll('[role=tab]')];let index=tabs.indexOf(tab);if(e.key==='ArrowRight')index=(index+1)%tabs.length;else if(e.key==='ArrowLeft')index=(index-1+tabs.length)%tabs.length;else if(e.key==='Home')index=0;else if(e.key==='End')index=tabs.length-1;else return;e.preventDefault();selectSource(tab.closest('.example-module'),tabs[index]);tabs[index].focus();});
});
document.addEventListener('laymesh:select-source',e=>selectSource(e.target.closest('.example-module'),e.target.closest('.example-module').querySelector('.source-files [role=tab]')));
const langLink=$('.lang-switch');const languageBase=langLink?.getAttribute('href');
const pairedFragments = new Set(JSON.parse(langLink?.dataset.fragments || '[]'));
function hashState(){let id;try{id=decodeURIComponent(location.hash.slice(1));}catch{return;}const panel=document.getElementById(id);if(panel?.matches('[data-source-alias],[role=tabpanel]')){const module=panel.closest('.example-module');selectSource(module,panel.matches('[data-source-alias]')?module.querySelector('.source-files [role=tab]'):document.getElementById(panel.getAttribute('aria-labelledby')),false);module.scrollIntoView();}if(langLink)langLink.href=languageBase+((/^example-|^L\d+$/.test(id)||pairedFragments.has(id))?'#'+encodeURIComponent(id):'');}
addEventListener('hashchange',hashState);hashState();
$$('.wrap-code').forEach(button=>button.addEventListener('click',()=>{const wrapped=button.closest('.code-block').classList.toggle('wrap');button.setAttribute('aria-pressed',String(wrapped));}));
$$('.copy-code').forEach(button=>button.addEventListener('click',async()=>{const block=button.closest('.code-block');const code=block.getSource?.()??block.querySelector('.code-raw').value;try{if(navigator.clipboard?.writeText)await navigator.clipboard.writeText(code);else{const field=document.createElement('textarea');field.value=code;field.style.cssText='position:fixed;opacity:0';document.body.append(field);field.select();if(!document.execCommand('copy'))throw new Error('Copy failed');field.remove();button.focus();}button.textContent=en?'Copied':'已复制';}catch{button.textContent=en?'Copy failed':'复制失败';}setTimeout(()=>button.textContent=en?'Copy':'复制',1500);}));
const search=$('.search-dialog');const input=search?.querySelector('input');const results=$('.search-results');const searchCount=$('.search-count');const searchTabs=$$('.search-tab');const searchBase=new URL(JSON.parse($('#search-data').textContent).base,location.href);
const KIND_WEIGHT={api:6,diagnostic:5,css:4,topic:3,cmap:2,example:1};
const KIND_LABEL={api:'API',css:'CSS',diagnostic:'E/W',cmap:en?'CMAP':'色图',topic:en?'Guide':'指南',example:en?'Example':'示例'};
const pages=(window.LAYMESH_SEARCH||[]).map(p=>{const title=p.title||'';const leaf=p.leaf||'';const group=p.group||'';const desc=p.desc||'';const terms=p.terms||'';const norm=s=>s.toLocaleLowerCase().replace(/-/g,'_');return{...p,kind:p.kind||'topic',url:new URL(p.url,searchBase).href,_t:title.toLocaleLowerCase(),_tn:norm(title),_l:leaf.toLocaleLowerCase(),_ln:norm(leaf),_d:desc.toLocaleLowerCase(),_all:`${title} ${leaf} ${group} ${desc} ${terms}`.toLocaleLowerCase()};});
let activeKind='all';
function scoreItem(p,query,words){
 if(!query)return(KIND_WEIGHT[p.kind]||0)*10;
 const qn=query.replace(/-/g,'_');
 let s=0;
 if(p._t===query||p._l===query||p._tn===qn||p._ln===qn)s+=1000;
 else if(p._t.startsWith(query)||p._l.startsWith(query)||p._tn.startsWith(qn)||p._ln.startsWith(qn))s+=450;
 else if(p._t.includes(query)||p._l.includes(query)||p._tn.includes(qn)||p._ln.includes(qn))s+=220;
 for(const w of words){const wn=w.replace(/-/g,'_');if(p._t===w||p._l===w||p._tn===wn||p._ln===wn)s+=180;else if(p._t.includes(w)||p._l.includes(w)||p._tn.includes(wn)||p._ln.includes(wn))s+=90;else if(p._d.includes(w))s+=30;else s+=10;}
 return s+(KIND_WEIGHT[p.kind]||0);
}
function renderHighlighted(container,text,query){
 if(!query){container.textContent=text;return;}
 const lower=text.toLocaleLowerCase();const idx=lower.indexOf(query);
 if(idx<0){container.textContent=text;return;}
 container.append(document.createTextNode(text.slice(0,idx)));
 const mark=document.createElement('mark');mark.textContent=text.slice(idx,idx+query.length);container.append(mark);
 container.append(document.createTextNode(text.slice(idx+query.length)));
}
function updateSearch(){
 const query=input.value.trim().toLocaleLowerCase();const words=query.split(/\s+/).filter(Boolean);
 const filtered=pages.filter(p=>(activeKind==='all'||p.kind===activeKind)&&words.every(w=>p._all.includes(w)));
 const matches=filtered.map(p=>({p,score:scoreItem(p,query,words)})).sort((a,b)=>b.score-a.score||a.p._t.localeCompare(b.p._t));
 if(searchCount)searchCount.textContent=query||activeKind!=='all'?String(matches.length):'';
 results.replaceChildren();
 for(const {p} of matches.slice(0,60)){
  const a=document.createElement('a');a.href=p.url;a.className='search-result';a.dataset.kind=p.kind;
  const head=document.createElement('div');head.className='search-result-head';
  const badge=document.createElement('span');badge.className='search-badge search-badge-'+p.kind;badge.textContent=KIND_LABEL[p.kind]||p.kind;
  const title=document.createElement('strong');title.className='search-result-title';renderHighlighted(title,p.title,query);
  const group=document.createElement('span');group.className='search-result-group';group.textContent=p.group||'';
  head.append(badge,title,group);a.append(head);
  if(p.desc){const desc=document.createElement('span');desc.className='search-result-desc';desc.textContent=p.desc;a.append(desc);}
  results.append(a);
 }
 if(!matches.length){const p=document.createElement('p');p.className='search-hint';p.textContent=en?'No matching symbols or topics':'没有找到匹配的接口、属性、诊断码或主题';results.append(p);}
}
searchTabs.forEach(btn=>btn.addEventListener('click',()=>{activeKind=btn.dataset.searchKind||'all';searchTabs.forEach(b=>b.setAttribute('aria-pressed',String(b===btn)));updateSearch();input?.focus();}));
function openSearch(){activeKind='all';searchTabs.forEach(b=>b.setAttribute('aria-pressed',String(b.dataset.searchKind==='all')));search.showModal();input.value='';updateSearch();input.focus();}$('.search-trigger')?.addEventListener('click',openSearch);input?.addEventListener('input',updateSearch);
input?.addEventListener('keydown',e=>{if(e.key==='ArrowDown'){e.preventDefault();results.querySelector('a')?.focus();}});
results?.addEventListener('keydown',e=>{const links=[...results.querySelectorAll('a')];const i=links.indexOf(document.activeElement);if(e.key==='ArrowDown'){e.preventDefault();links[Math.min(i+1,links.length-1)]?.focus();}if(e.key==='ArrowUp'){e.preventDefault();if(i<=0)input.focus();else links[i-1].focus();}});
$$('[data-filter]').forEach(button=>button.addEventListener('click',()=>{$$('[data-filter]').forEach(b=>b.setAttribute('aria-pressed',String(b===button)));$$('.gallery-grid [data-category]').forEach(card=>card.hidden=button.dataset.filter!=='all'&&card.dataset.category!==button.dataset.filter);}));
const lightbox=$('.image-dialog');const stage=$('.image-stage');const large=lightbox?.querySelector('img');let zoom=1,fitWidth=0,lastImage=null;
function zoomTo(value){zoom=Math.max(.25,Math.min(8,value));large.style.width=fitWidth*zoom+'px';large.style.height='auto';$('.image-reset').textContent=Math.round(zoom*100)+'%';}
$$('.preview-image').filter(img=>!img.closest('a,.example-module')).forEach(img=>{img.tabIndex=0;img.setAttribute('role','button');img.setAttribute('aria-label',(en?'Enlarge: ':'放大：')+img.alt);const open=()=>{lastImage=img;large.src=img.dataset.full||img.currentSrc;large.alt=img.alt;lightbox.querySelector('p').textContent=img.alt;lightbox.showModal();const ratio=Number(img.dataset.aspectRatio)||(Number(img.getAttribute('width'))||img.naturalWidth)/(Number(img.getAttribute('height'))||img.naturalHeight)||1;fitWidth=Math.min(stage.clientWidth-40,(stage.clientHeight-40)*ratio);zoomTo(1);stage.scrollTo(0,0);};img.addEventListener('click',open);img.addEventListener('keydown',e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();open();}});});
$('.image-zoom-in')?.addEventListener('click',()=>zoomTo(zoom*1.5));$('.image-zoom-out')?.addEventListener('click',()=>zoomTo(zoom/1.5));$('.image-reset')?.addEventListener('click',()=>zoomTo(1));$('.image-close')?.addEventListener('click',()=>lightbox.close());lightbox?.addEventListener('close',()=>lastImage?.focus());
let drag;stage?.addEventListener('pointerdown',e=>{if(e.button!==0)return;drag={x:e.clientX,y:e.clientY,left:stage.scrollLeft,top:stage.scrollTop};stage.setPointerCapture(e.pointerId);e.preventDefault();});stage?.addEventListener('pointermove',e=>{if(drag){stage.scrollLeft=drag.left-(e.clientX-drag.x);stage.scrollTop=drag.top-(e.clientY-drag.y);}});stage?.addEventListener('pointerup',()=>drag=null);stage?.addEventListener('pointercancel',()=>drag=null);
document.addEventListener('keydown',e=>{if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='k'){e.preventDefault();openSearch();}if(e.key==='/'&&!search.open&&!['INPUT','TEXTAREA'].includes(document.activeElement?.tagName)&&!document.activeElement?.closest('.cm-editor')){e.preventDefault();openSearch();}if(e.key==='Escape'&&!document.querySelector('dialog[open]:not(.search-dialog):not(.image-dialog)')){if(document.body.classList.contains('menu-open')){closeMenu();menu.focus();}else if(!search.open&&!lightbox.open&&root.dataset.toc==='open'){setToc(false);tocButton?.focus();}}});
try{const legacyTarget=document.getElementById(decodeURIComponent(location.hash.slice(1)));if(legacyTarget?.classList.contains('legacy-redirect'))location.replace(legacyTarget.href);}catch{}

// Record intent even before the editor module and WASM finish loading.
$$('.startup-play').forEach(button=>button.addEventListener('click',()=>{
 const module=button.closest('.example-module');module.dataset.playRequested='true';
 button.textContent=en?'Play when ready':'准备后播放';button.disabled=true;
 module.dispatchEvent(new CustomEvent('laymesh:play'));
}));
if(document.querySelector('.example-module[data-entry]'))import(new URL('./live/editor.js',import.meta.url));
document.addEventListener('laymesh:lightbox',e=>{const img=e.detail.image;lastImage=img;const ratio=Number(img.dataset.aspectRatio)||(Number(img.getAttribute('width'))||img.naturalWidth)/(Number(img.getAttribute('height'))||img.naturalHeight)||1;fitWidth=Math.min(stage.clientWidth-40,(stage.clientHeight-40)*ratio);zoomTo(1);});

const apiFilter = document.getElementById('api-filter');
if (apiFilter) {
 const entries = [...document.querySelectorAll('.api-entry')];
 const rows = [...document.querySelectorAll('article table tbody tr')].filter(row => !row.closest('.api-entry'));
 const count = apiFilter.closest('.api-filter-bar').querySelector('output');
 const items = [...entries, ...rows].map(element => [element, (element.textContent + ' ' + (element.dataset.search || '')).toLocaleLowerCase()]);
 apiFilter.addEventListener('input', () => {
   const query = apiFilter.value.trim().toLocaleLowerCase();
   let matches = 0;
   for (const [element, text] of items) {
     element.hidden = !text.includes(query);
     if (!element.hidden) matches++;
   }
   count.textContent = query ? String(matches) : '';
 });
}

const cmapFilter = document.getElementById('cmap-filter');
if (cmapFilter) {
 const cards = [...document.querySelectorAll('.cmap-card')];
 const sects = [...document.querySelectorAll('.cmap-section')];
 const btns = [...document.querySelectorAll('[data-cmap-filter]')];
 const out = document.querySelector('.cmap-count');
 let cat = 'all';
 const applyCmap = () => {
  const q = cmapFilter.value.trim().toLocaleLowerCase();
  let visible = 0;
  for (const card of cards) {
   const okCat = cat === 'all' || (cat === 'colorblind' ? card.dataset.cmapCb === 'true' : cat === 'perceptual' ? card.dataset.cmapPerc === 'true' : card.dataset.cmapCat === cat);
   const okQ = !q || (card.dataset.cmapSearch || '').includes(q);
   card.hidden = !(okCat && okQ);
   if (!card.hidden) visible++;
  }
  for (const s of sects) s.hidden = !s.querySelector('.cmap-card:not([hidden])');
  if (out) out.textContent = (q || cat !== 'all') ? String(visible) : '';
 };
 cmapFilter.addEventListener('input', applyCmap);
 btns.forEach(b => b.addEventListener('click', () => {
  cat = b.dataset.cmapFilter || 'all';
  btns.forEach(x => x.setAttribute('aria-pressed', String(x === b)));
  applyCmap();
 }));
 document.querySelectorAll('.cmap-copy').forEach(btn => btn.addEventListener('click', async () => {
  const text = btn.dataset.copy || '';
  try {
   if (navigator.clipboard?.writeText) await navigator.clipboard.writeText(text);
   btn.textContent = en ? 'Copied' : '已复制';
  } catch { btn.textContent = en ? 'Failed' : '失败'; }
  setTimeout(() => btn.textContent = en ? 'Copy' : '复制', 1200);
 }));
}
