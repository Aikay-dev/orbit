'use strict';
const $=s=>document.querySelector(s),side=$('#side'),head=$('#head'),main=$('#main'),modal=$('#modal');
const paths={
overview:'M3 4h7v7H3z M14 4h7v4h-7z M3 15h7v6H3z M14 12h7v9h-7z',
folder:'M3 6a2 2 0 0 1 2-2h5l2 3h7a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z M3 10h18',
history:'M3 11a9 9 0 1 1 2 7 M3 5v6h6 M12 7v5l3 2',
review:'M8 5H5a1 1 0 0 0-1 1v14h16V6a1 1 0 0 0-1-1h-3 M8 3h8v4H8z M8 13l3 3 5-6',
drive:'M3 13l3-9h12l3 9 M3 13h18v7H3z M16 16.5h2 M6 16.5h1',
settings:'M9 4l1-2h4l1 2 2 1 2-.4 2 3.5-1.6 1.8v4l1.6 1.8-2 3.5-2-.4-2 1-1 2h-4l-1-2-2-1-2 .4-2-3.5L4.6 14v-4L3 8.1l2-3.5L7 5z M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0',
help:'M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0 M9 9a3 3 0 1 1 4.5 2.6C12 12.4 12 13 12 14 M12 17h.01',
panel:'M3 4h18v16H3z M9 4v16',down:'M6 9l6 6 6-6',next:'M9 5l7 7-7 7',arrow:'M3 12h18 M14 5l7 7-7 7',search:'M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 0 1 15 0 M16 16l5 5',
refresh:'M20 5v6h-6 M4 19v-6h6 M4 8a9 9 0 0 1 16 2 M20 16a9 9 0 0 1-16-2',
info:'M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0 M12 11v5 M12 7.5h.02',
warn:'M10.5 4a1.7 1.7 0 0 1 3 0l8 14a1.7 1.7 0 0 1-1.5 2.5H4A1.7 1.7 0 0 1 2.5 18z M12 9v5 M12 17h.01',sort:'M12 4v16 M6 14l6 6 6-6',up:'M12 20V4 M6 10l6-6 6 6',close:'M6 6l12 12 M6 18L18 6',
file:'M5 2h9l5 5v15H5z M14 2v6h5 M9 13h6 M9 17h5',check:'M4 13l5 5L20 6',
copy:'M9 8h12v13H9z M5 16H3V3h12v2',map:'M3 3h18v18H3z M13 3v18 M13 12h8',list:'M3 6h2 M9 6h12 M3 12h2 M9 12h12 M3 18h2 M9 18h12',type:'M3 3h8l10 10-8 8L3 11z M7 7h.1',
stop:'M6 6h12v12H6z',lock:'M5 10h14v11H5z M8 10V7a4 4 0 0 1 8 0v3',plus:'M4 12h16 M12 4v16',eye:'M2 12Q12 -3 22 12Q12 27 2 12 M15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0',clock:'M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0 M12 6v6l4 2'
};
const I=k=>'<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="'+paths[k]+'"/></svg>';
const logo='<svg width="35" height="35" viewBox="0 0 36 36" fill="none" aria-hidden="true"><circle cx="18" cy="18" r="11.5" stroke="currentColor" stroke-width="4.3"/><ellipse cx="18" cy="18" rx="18" ry="6.6" transform="rotate(-36 18 18)" stroke="var(--side)" stroke-width="4"/><ellipse cx="18" cy="18" rx="18" ry="6.6" transform="rotate(-36 18 18)" stroke="currentColor" stroke-width="1.8"/><circle cx="31.7" cy="7" r="3" fill="currentColor" stroke="var(--side)" stroke-width="1"/></svg>';
const folderIcon='<svg class="foldericon" viewBox="0 0 28 24" aria-hidden="true"><path d="M1 4a2 2 0 0 1 2-2h8l3 3h10a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2z" fill="#e69a29"/><rect x="3" y="6" width="21" height="9" fill="#fff3d4" rx="1"/><path d="M1 9q0-1 1-1h24q1 0 1 1l-1 11q0 2-2 2H4q-2 0-2-2z" fill="#ffca59"/><path d="M2 19h24l-.2 1.5Q25.6 22 24 22H4q-1.8 0-1.9-1.5z" fill="#fabc47"/></svg>';
const esc=s=>String(s).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;');
const nav=[['Overview','overview'],['Explorer','folder'],['Changes','history'],['Review','review']];
const cats=['Applications','Developer files','System','Media','Documents','Other files','Unaccounted','Free space'];
const colors=['#6755e8','#3888ef','#21b69d','#eea447','#da72ad','#91a3bc','#737e96','var(--track)'];

const send=(...args)=>window.chrome.webview.postMessage(args.join('\t'));
const num=n=>n.toLocaleString();
const prefs={theme:'System',unit:'GiB',dense:false,paths:true,engine:'Batch',history:false,keep:'2'};
const track=(n,color)=>'<div class="track"><i style="width:'+Math.min(100,Math.max(0,n))+'%;background:'+color+'"></i></div>';
const btn=(a,t,ic='',cl='btn')=>'<button class="'+cl+'" data-a="'+a+'">'+(ic?I(ic):'')+t+'</button>';
const icon=(a,t,ic)=>'<button class="icon" aria-label="'+t+'" title="'+t+'" data-a="'+a+'">'+I(ic)+'</button>';
const heading=(name,sub,extra='')=>'<div class="spread pagehead"><div class="grow"><h1>'+esc(name)+'</h1><p class="ell" title="'+esc(sub)+'">'+esc(sub)+'</p></div>'+extra+'</div>';
const tip=t=>'<div class="tip">'+I('info')+esc(t)+'</div>';
const choice=(key,values,val,label)=>'<select aria-label="'+label+'" data-choice="'+key+'">'+values.map(x=>'<option value="'+esc(x[0])+'" '+(String(val)===String(x[0])?'selected':'')+'>'+esc(x[1])+'</option>').join('')+'</select>';
const tabs=(list,selected,key)=>'<div class="tabs">'+list.map(([name,ic])=>btn(key+':'+name,name,ic,selected===name?'on':'')).join('')+'</div>';
const panel=(title,body,b='')=>'<section class="card space"><div class="spread panelhead"><h2>'+esc(title)+'</h2>'+b+'</div>'+body+'</section>';
let drives=[],drive='',report=null,active='',busy=false,stats=null,page='Overview',config='General',tab='Folders',query='',filter='',arg='',parent=0,offset=0,min=0,sort='-size',list=null,seq=0,selected=null,error='',historyData=[],compare=1,changeFilter=0,toastTimer,smoke=false;
let scanEngine='Batch';
const disk=()=>drives.find(d=>d.key===drive);
const diskName=d=>d?d.label+' ('+d.key+':)':'Choose drive';
const current=()=>report&&report.scope===active?report:null;
const now=()=>new Date().toLocaleString();
function size(n){
    if(n===undefined||n===null||!Number.isFinite(n))return '—';
    const base=prefs.unit==='GB'?1000:1024;
    const units=base===1000?['B','KB','MB','GB','TB','PB']:['B','KiB','MiB','GiB','TiB','PiB'];
    let k=0;
    while(Math.abs(n)>=base&&k<units.length-1){n/=base;k++}
    return n.toLocaleString(undefined,{maximumFractionDigits:k?2:0})+' '+units[k]
}
function duration(ms){
    return ms<1000?Math.round(ms)+' ms':ms<60000?(ms/1000).toFixed(1)+' s':Math.floor(ms/60000)+' min '+Math.floor(ms/1000%60)+' s'
}
function save(){
    while(historyData.length>16)historyData.pop();
    while(JSON.stringify(historyData).length>950000)historyData.pop();
    send('save',JSON.stringify({prefs,historyData}))
}
function toast(msg){
    const t=$('#toast');clearTimeout(toastTimer);t.textContent=msg;t.hidden=false;
    toastTimer=setTimeout(()=>t.hidden=true,3700)
}
function show(title,html){
    modal.innerHTML='<div class="spread"><h2 id="modalHeading">'+esc(title)+'</h2>'+icon('dismiss','Close','close')+'</div>'+html;
    if(!modal.open)modal.showModal()
}
function blank(name,sub,a,label){
    return '<div class="card blank"><div class="tile">'+I('info')+'</div><h2>'+esc(name)+'</h2><p>'+esc(sub)+'</p>'+(a?btn(a,label):'')+'</div>'
}
function reset(){
    query='';filter='';arg='';parent=0;offset=0;min=0;tab='Folders';sort='-size';list=null;seq++;
}
function go(name){page=name;reset();if(name==='Settings')config='General';render(true)}
function choose(key){
    if(busy){toast('Stop this scan before switching drives.');return}
    drive=key;active=disk()?.root||'';error='';go('Overview')
}
function scan(target){
    if(busy)return;
    target=target||(current()?'again':drive);
    if(!target){toast('Choose an NTFS drive or folder.');return}
    send('scan',target,prefs.engine.toLowerCase())
}
function drawNav(){
    const d=disk();
    side.innerHTML='<button data-a="go:Overview" class="brand" aria-label="ORBIT home">'+logo+'<span>ORBIT</span></button>'+
        nav.map(([n,i])=>'<button title="'+n+'" aria-label="'+n+'" class="nav '+(page===n?'on':'')+'" data-a="go:'+n+'">'+I(i)+'<span>'+n+'</span></button>').join('')+
        '<div class="cap">DRIVES</div>'+drives.map(v=>'<button class="drive '+(drive===v.key?'sel':'')+'" data-a="drive:'+v.key+'" title="'+esc(diskName(v))+'"><div class="row">'+I('drive')+'<span class="ell"><b>'+esc(diskName(v))+'</b></span></div>'+track(100*(1-v.free/v.capacity),v.free/v.capacity<.05?'#e98e48':'#7563e9')+'<small>'+size(v.free)+' free</small></button>').join('')+
        btn('folder','<span>Scan a folder</span>','plus','nav')+'<div class="spacer"></div>'+
        btn('go:Settings','<span>Settings</span>','settings','nav '+(page==='Settings'?'on':''))+btn('help','<span>Help & shortcuts</span>','help','nav')+
        '<div class="row foot">'+I('lock')+'Read-only · Local</div>';
    const label=active&&active!==d?.root?active:diskName(d);
    head.innerHTML=icon('sidebar','Toggle sidebar','panel')+'<i class="divider"></i>'+btn('picker','<span title="'+esc(label)+'" class="ell">'+esc(label)+'</span>'+I('down'),'drive','scope')+
        '<form id="search" class="search"><label for="q">'+I('search')+'</label><input id="q" type="search" autocomplete="off" maxlength="240" aria-label="Search current scan" placeholder="Search files and folders" value="'+esc(query)+'"><kbd>Ctrl K</kbd></form>'+
        '<div class="split">'+(busy?btn('stop','Stop','stop','btn primary'):btn('scan',current()?'Rescan':'Scan drive','refresh','btn primary'))+'<button aria-label="Scan options" title="Scan options" class="btn primary" data-a="menu">'+I('down')+'</button></div>'
}
function ring(values,number,caption,interactive){
    const total=values.reduce((sum,n)=>sum+n,0)||1;
    let start=0;
    const arcs=values.map((n,i)=>{
        const arc=n*100/total,pos=-start;start+=arc;
        if(!n)return '';
        return '<circle cx="110" cy="110" r="93" fill="none" pathLength="100" stroke="'+colors[i]+'" stroke-width="17" stroke-dasharray="'+Math.max(0,arc-Math.min(.45,arc*.12))+' 100" stroke-dashoffset="'+pos+'" transform="rotate(-90 110 110)" '+(interactive?'role="button" data-a="cat:'+i+'"':'')+'><title>'+esc(interactive?cats[i]:i===7?'Free':'Used')+' · '+size(n)+'</title></circle>'
    }).join('');
    return '<div class="ring"><svg viewBox="0 0 220 220">'+arcs+'</svg><div class="center"><div class="num">'+number+'</div><div class="sm">'+caption+'</div></div></div>'
}
function landing(){
    const d=disk();
    if(!d)return blank('No local NTFS drive found','Connect a supported drive and refresh.','refresh','Refresh drives');
    const used=d.capacity-d.free,percent=100*used/d.capacity;
    return heading('Storage overview',diskName(d)+'  ·  NTFS')+
        '<section class="card overview">'+ring([used,0,0,0,0,0,0,d.free],percent.toFixed(1)+'%','Space used',false)+
        '<div class="breakdown"><div class="summary"><span class="fig">'+size(used)+'</span><span class="muted">used of '+size(d.capacity)+'</span><span class="free"><b>'+size(d.free)+'</b> free</span></div><h2 class="space">What’s taking up space?</h2><p class="intro">Scan the drive for a breakdown by folder and file type, or choose a single folder to inspect.</p><div class="row wrap">'+btn('scan','Scan '+d.key+':','drive','btn primary')+btn('folder','Choose folder','folder')+'</div></div></section>'+
        panel('After a scan',[
            ['folder','Explore storage','Browse folders, search by name or zoom into the storage map.'],
            ['history','Track changes','Enable local history to compare folder sizes between scans.'],
            ['review','Review large items','See what common caches, installers and virtual disks contain.']
        ].map(x=>'<div class="group row"><div class="tile">'+I(x[0])+'</div><div><b>'+x[1]+'</b><p>'+x[2]+'</p></div></div>').join(''))+
        tip('ORBIT scans file metadata locally. No files are deleted.')
}
function overview(){
    const r=current(),v=r.volume;
    const used=v?v.capacity-v.free:r.size,gap=used-r.size;
    const reconciled=v&&!r.cancelled&&v.available===v.free&&gap>=0;
    const values=[...r.categories,...(reconciled?[gap,v.free]:[])];
    const partial=r.denied+r.vanished+r.errors+r.skipped;
    const total=reconciled?v.capacity:r.size;
    const summary=reconciled?'<span class="fig">'+size(used)+'</span><span class="muted">used of '+size(total)+'</span><span class="free"><b>'+size(v.free)+'</b> free</span>':'<span class="fig">'+size(r.size)+'</span><span class="muted">measured in '+num(r.files)+' files</span>';
    return heading('Storage overview',r.date+'  ·  '+duration(r.elapsed)+'  ·  '+num(r.files)+' files',btn('coverage',(r.cancelled?'Stopped':partial?'Partial scan':'Scan complete')+I('next'),partial||r.cancelled?'warn':'check','badge '+(partial||r.cancelled?'':'ok')))+
        '<section class="card overview">'+ring(values,reconciled?(100*used/total).toFixed(1)+'%':num(r.dirs),reconciled?'Space used':'Folders scanned',true)+
        '<div class="breakdown"><div class="summary">'+summary+'</div><div class="legend">'+values.map((n,i)=>'<button data-a="cat:'+i+'"><i class="dot" style="background:'+colors[i]+'"></i><span class="grow ell">'+esc(cats[i])+'</span><b>'+size(n)+'</b>'+(i===6?I('info'):'')+'</button>').join('')+'</div></div></section>'+
        panel('Largest folders',r.roots.length?table(r.roots.slice(0,6),total,false):'<p class="padded">No subfolders found. Explorer also shows loose files.</p>',btn('go:Explorer','View all '+I('arrow'),'','link'))+
        tip('Categories are estimates based on names and paths. A * marks incomplete folder coverage.')
}
function coverage(){
    const r=current();if(!r)return;
    let note='';
    if(r.volume&&!r.cancelled&&r.volume.available===r.volume.free){
        const diff=r.volume.capacity-r.volume.free-r.size;
        note='<div class="detail"><b>'+(diff>=0?'Unaccounted space':'Measured above drive usage')+' · '+size(Math.abs(diff))+'</b><p>Protected folders, system metadata, snapshots or changes during scanning can affect this difference. It is not necessarily reclaimable.</p></div>'
    }
    show('Scan details','<div class="detail">'+esc(r.scope)+'</div>'+note+[
        ['Allocated',size(r.size)],['Logical',size(r.logical)],['Files',num(r.files)],['Directories',num(r.dirs)],['Extra hard links',num(r.links)],['Access denied',num(r.denied)],['Skipped links or offline',num(r.skipped)],['Disappeared',num(r.vanished)],['Other errors',num(r.errors)]
    ].map(([k,v])=>'<div class="spread group"><span>'+k+'</span><b>'+v+'</b></div>').join('')+r.warnings.map(x=>'<div class="detail">'+esc(x)+'</div>').join('')+'<div class="actions">'+btn('scan','Rescan','refresh','btn primary')+'</div>')
}

function table(rows,scale,sortable=true){
    const label=(k,n,c='')=>sortable?btn('sort:'+k,n+(sort.replace('-','')===k?I(sort.startsWith('-')?'sort':'up'):''),'',c):'<span class="'+c+'">'+n+(k==='size'?' ↓':'')+'</span>';
    return '<div class="table"><div class="tr th">'+label('name','Name')+'<span class="bar">Share</span>'+label('count','Files','count right')+label('size','On disk','right')+'<span></span></div>'+rows.map(i=>{
        const item='<div class="row">'+(i.dir?folderIcon:'<div class="fileicon">'+I('file')+'</div>')+'<div><div class="ell"><b>'+esc(i.name)+(i.partial?' *':'')+'</b></div>'+(prefs.paths?'<small class="ell">'+esc(i.path.slice(0,-i.name.length))+'</small>':'')+'</div></div>';
        return '<div class="line"><button class="tr" title="'+esc(i.path)+'" data-a="item:'+i.id+'">'+item+track(100*i.size/Math.max(1,scale),'#8373ee')+'<span class="right muted count">'+(i.dir?num(i.count):'—')+'</span><span class="right size">'+size(i.size)+'</span></button>'+icon('detail:'+i.id,'Details for '+esc(i.name),'info')+'</div>'
    }).join('')+'</div>'
}
function request(){
    const kind=page==='Review'?'review':filter||({'Folders':'children','Large files':'files','File types':'types','Map':'children'}[tab]);
    send('query',kind,++seq,parent,min,sort,offset,arg.replace(/[\t\r\n]/g,' '));
}
function explorer(){
    const title=page==='Review'?'Review':'Explorer';
    const f=filter==='search'?'Search for “'+query+'”':filter==='category'?cats[Number(arg)]:filter==='ext'?arg?'.'+arg:'No extension':'';
    let h=heading(title,title==='Review'?'Potential items to inspect. Suggestions do not imply that removal is safe.':f||active,
        filter?btn('clear','Clear filter','close'):'');
    if(page==='Explorer')h+=tabs([['Folders','folder'],['Large files','file'],['File types','type'],['Map','map']],tab,'tab');
    const ancestors=list?.ancestors||[];
    const context=ancestors.at(-1);
    const crumbs=ancestors.map((i,k)=>(k?I('next'):'')+btn('open:'+i.id,esc(i.name),k?'':'drive','')).join('');
    const base=prefs.unit==='GB'?1e9:1073741824;
    h+='<div class="tools"><div class="crumbs grow">'+(filter||page==='Review'?'':crumbs)+'</div>'+(context&&context.id?btn('detail:'+context.id,'Folder info','info'):'')+choice('min',[[0,'All sizes'],[base/10,'≥ 0.1 '+prefs.unit],[base,'≥ 1 '+prefs.unit],[base*5,'≥ 5 '+prefs.unit],[base*10,'≥ 10 '+prefs.unit]],min,'Minimum size')+'</div>';
    if(!list)return h+'<p>Loading results…</p>';
    const rows=list.items;
    if(!rows.length)return h+blank('No matching items',context?.partial?'Some entries could not be read.':'Try a different folder or a lower size limit.','clear','Back to scan root');
    if(page==='Review'){
        h+='<div class="card">'+rows.map(i=>'<button class="group row" data-a="detail:'+i.id+'">'+(i.dir?folderIcon:I('file'))+'<div class="grow"><b class="ell">'+esc(i.name)+'</b><p>'+esc(i.note)+'</p><small class="ell">'+esc(i.path)+'</small></div><b>'+size(i.size)+'</b>'+I('next')+'</button>').join('')+'</div>'
    }else if(tab==='Map'&&!filter){
        const valid=rows.filter(i=>i.size>0);
        h+=valid.length?'<div class="card padded"><div class="map">'+mapTiles(valid,true)+'</div></div>'+tip('Area represents the allocated bytes on this page. Select a block or use the table below.'):'';
        h+='<div class="card space">'+table(rows,context.size)+'</div>'
    }else if(tab==='File types'&&!filter){
        h+='<div class="card">'+rows.map((i,k)=>'<button class="group row" data-a="ext:'+k+'"><div class="tile">'+I('file')+'</div><b class="grow ell">'+(i.ext?'.'+esc(i.ext):'No extension')+'</b><span class="muted">'+num(i.count)+' files</span><b>'+size(i.size)+'</b>'+I('next')+'</button>').join('')+'</div>'
    }else h+='<div class="card">'+table(rows,context.size)+'</div>';
    return h+'<div class="spread space"><span class="muted">'+num(offset+1)+'–'+num(offset+rows.length)+' of '+num(list.count)+'</span><div class="row">'+(offset?btn('prev','Previous'):'')+(offset+rows.length<list.count?btn('next','Next'):'')+'</div></div>'
}
function mapTiles(rows,horizontal){
    if(rows.length===1){
        const i=rows[0];return '<button class="block" title="'+esc(i.name)+' · '+size(i.size)+'" style="background:'+['#5d51d5','#3275d0','#148a79','#aa6622','#ae4e82','#63718c'][i.cat]+'" data-a="item:'+i.id+'"><b class="ell">'+esc(i.name)+'</b><span>'+size(i.size)+'</span></button>'
    }
    const total=rows.reduce((s,x)=>s+x.size,0);let i=0,sum=0;
    do{sum+=rows[i++].size}while(i<rows.length-1&&sum<total*.45);
    return '<div class="branches" style="flex-direction:'+(horizontal?'row':'column')+'">'+[rows.slice(0,i),rows.slice(i)].map((chunk,k)=>'<div class="branch" style="flex:'+((k?total-sum:sum)/total)+'">'+mapTiles(chunk,!horizontal)+'</div>').join('')+'</div>'
}
function findItem(id){
    return [...(list?.items||[]),...(list?.ancestors||[]),...(current()?.roots||[])].find(n=>n.id===+id)
}
function detail(i){
    if(!i)return;
    selected=i;
    show(i.name,'<div class="detail">'+esc(i.path)+'</div>'+[
        ['Allocated',size(i.size)],['Logical',size(i.logical)],i.dir?['Files',num(i.count)]:['Category',cats[i.cat]]
    ].map(([n,v])=>'<div class="spread group"><span>'+n+'</span><b>'+esc(v)+'</b></div>').join('')+
        (i.partial?'<p>Some entries were skipped or inaccessible.</p>':'')+(i.note?'<p>'+esc(i.note)+'</p>':'')+
        '<div class="actions">'+btn('copy','Copy path','copy')+btn('reveal','Show in Explorer','folder','btn primary')+(i.dir?btn('open:'+i.id,'Browse folder','list'):'')+'</div>')
}
function scopeId(r){
    const d=drives.find(x=>r.scope.toUpperCase().startsWith(x.root.toUpperCase()));
    return d?.serial?d.serial+'|'+r.scope+'|'+r.engine:null
}
function snapshot(r){
    const key=scopeId(r);
    if(!prefs.history||r.cancelled||!key)return;
    let retained=1;
    historyData=historyData.filter(x=>x.key!==key||retained++<Number(prefs.keep));
    historyData.unshift({key,date:r.date,stamp:r.stamp,rows:r.roots.filter(i=>!i.partial).map(i=>[i.name,i.size])});
    save()
}
function changes(){
    const r=current();
    const h=heading('Changes','Compare measured top-level folders for the same scan location.');
    if(!prefs.history)return h+blank('History is off','Enable local history to compare future scans.','config:History','History settings');
    if(!r||r.cancelled)return h+blank('A completed scan is required','Stopped scans are excluded from comparisons.','go:Overview','Overview');
    const prev=historyData.filter(x=>x.key===scopeId(r)&&x.stamp<r.stamp);
    if(!prev.length)return h+blank('No previous scan yet','Scan this location again with history enabled.','scan','Rescan');
    compare=Math.min(compare,prev.length);
    const earlier=prev[compare-1],before=new Map(earlier.rows);
    const matched=r.roots.filter(i=>!i.partial&&before.has(i.name)).map(i=>[i,i.size-before.get(i.name)]).sort((a,b)=>Math.abs(b[1])-Math.abs(a[1]));
    const grew=matched.reduce((s,[,v])=>s+Math.max(0,v),0),shrunk=matched.reduce((s,[,v])=>s+Math.min(0,v),0);
    const rows=matched.filter(([,v])=>!changeFilter||Math.sign(v)===changeFilter);
    const pick='<div class="tools"><span>Compare with</span>'+choice('compare',prev.map((x,k)=>[k+1,x.date]),compare,'Previous scan')+'</div>';
    if(!matched.length)return h+pick+blank('No comparable folders','Only fully measured top-level folders in both scans can be compared.','go:Explorer','Explore files');
    return h+pick+'<div class="tiles">'+[['Net change',grew+shrunk],['Added',grew],['Reduced',shrunk]].map(([n,v])=>'<div class="card padded"><p>'+n+'</p><div class="num '+(v<0?'green':'')+'">'+(v>0?'+':'')+size(v)+'</div></div>').join('')+'</div>'+
        panel('Folder changes',rows.map(([i,v])=>'<button data-a="open:'+i.id+'" class="group row">'+folderIcon+'<div class="grow"><b>'+esc(i.name)+'</b><p>'+size(i.size-v)+' → '+size(i.size)+'</p></div><b class="'+(v<0?'green':v?'red':'')+'">'+(v>0?'+':'')+size(v)+'</b>'+I('next')+'</button>').join('')||'<p class="padded">No changes in this direction.</p>',choice('delta',[[0,'All folders'],[1,'Grew'],[-1,'Shrank']],changeFilter,'Direction'))+
        tip('Up to 200 top-level folders per scan. Incomplete folders, missing matches and loose files are excluded.')
}

function settings(){
    let html=heading('Settings','Preferences are stored on this PC.')+tabs([['General',''],['Scanning',''],['History',''],['About','']],config,'config');
    function group(n,t,k,opt){
        return '<div class="spread group"><div class="grow"><b>'+n+'</b><p>'+t+'</p></div>'+(opt?choice(k,opt.map(x=>[x,x]),prefs[k],n):'<button class="sw" role="switch" aria-label="'+n+'" aria-checked="'+prefs[k]+'" data-a="toggle:'+k+'"></button>')+'</div>'
    }
    let body='';
    if(config==='General')body=group('Appearance','Use the Windows theme or choose your own.','theme',['System','Light','Dark'])+group('Size units','GiB uses powers of 1024. GB uses powers of 1000.','unit',['GiB','GB'])+group('Compact rows','Fit more items on screen.','dense')+group('Show parent paths','Display the folder under each name.','paths');
    if(config==='Scanning')body=group('Scan engine','Batch collects metadata in groups. Walk queries each file for diagnostics.','engine',['Batch','Walk'])+'<div class="group"><b>Scan boundaries</b><p>Local NTFS drives only. ORBIT skips reparse points and offline placeholders and counts hard links once.</p></div><div class="group"><b>Read-only access</b><p>Scan on demand using your current Windows permissions. No file removal or telemetry.</p></div>';
    if(config==='History')body=group('Keep scan history','Save local paths, folder names and totals after scanning. Turning this off stops new snapshots.','history')+'<div class="spread group"><div class="grow"><b>Retention per location</b><p>Up to 16 snapshots across all locations. Older entries expire first.</p></div>'+choice('keep',[['2','2 scans'],['5','5 scans'],['10','10 scans']],prefs.keep,'Retention')+'</div><div class="spread group"><div class="grow"><b>Clear all history</b><p>'+historyData.length+' saved snapshots. Current scan results stay open.</p></div>'+btn('clearHistory','Clear history')+'</div>';
    if(config==='About')body='<div class="group"><div class="row">'+logo+'<h2>ORBIT 0.2.0</h2></div><p>Windows storage explorer · Rust and WebView2</p><p>MIT License · Aikay-dev and ORBIT contributors</p><p>github.com/Aikay-dev/orbit</p></div><div class="group"><b>About the totals</b><p>Folder sizes include their descendants. Allocated size can differ from logical file length. Categories use names and paths to estimate purpose. The first path for a hard link receives the allocation.</p></div><div class="group">'+btn('help','Keyboard shortcuts','help')+'</div>';
    return html+'<div class="card">'+body+'</div>'
}
function running(){
    return heading('Scanning storage',active)+
        '<div class="card live padded"><div class="spread"><div><h2>Reading file metadata</h2><p id="elapsed">Starting…</p></div>'+btn('stop','Stop scan','stop')+'</div><div class="track"><i></i></div></div>'+
        '<div class="tiles">'+[['Files','files'],['Directories','dirs'],['Measured','size']].map(([n,k])=>'<div class="card padded"><p>'+n+'</p><div class="num" id="'+k+'">—</div></div>').join('')+'</div>'+tip('You can stop at any time and explore the partial results.')
}
function progress(){
    if(!stats||!$('#elapsed'))return;
    $('#elapsed').textContent=duration(stats.elapsed)+' elapsed';
    $('#files').textContent=num(stats.files);$('#dirs').textContent=num(stats.dirs);$('#size').textContent=size(stats.size)
}
function render(scroll=false){
    document.body.classList.toggle('tight',prefs.dense);
    document.documentElement.dataset.theme=prefs.theme==='System'?(matchMedia('(prefers-color-scheme: dark)').matches?'dark':'light'):prefs.theme.toLowerCase();
    drawNav();
    if(page==='Settings')main.innerHTML=settings();
    else if(busy){main.innerHTML=running();progress()}
    else if(error)main.innerHTML=blank('Unable to scan',error,'picker','Select location');
    else if(page==='Changes')main.innerHTML=changes();
    else if(!current())main.innerHTML=landing();
    else if(page==='Overview')main.innerHTML=overview();
    else{main.innerHTML=explorer();if(!list)request()}
    if(scroll)window.scrollTo(0,0)
}
function action(a){
    const [key,v]=a.split(':');if(modal.open)modal.close();
    if(key!=='sidebar')document.body.classList.remove('open');
    switch(key){
        case 'go':return go(v);
        case 'drive':return choose(v);
        case 'sidebar':document.body.classList.toggle(innerWidth<=940?'open':'slim');return;
        case 'dismiss':return;
        case 'refresh':return send('refresh');
        case 'tray':return send('tray');
        case 'picker':return show('Select a location',drives.map(d=>btn('drive:'+d.key,esc(diskName(d))+' · '+size(d.free)+' free','drive','choice')).join('')+btn('folder','Scan a folder…','folder','choice')+btn('refresh','Refresh drives','refresh','choice'));
        case 'menu':return show('Options',(busy?btn('stop','Stop scan','stop','choice'):btn('driveScan','Scan full drive','drive','choice')+btn('folder','Scan a folder…','folder','choice'))+btn('config:Scanning','Scan settings','settings','choice')+btn('tray','Minimize to tray','down','choice'));
        case 'driveScan':return scan(drive);
        case 'folder':return scan('folder');
        case 'scan':return scan();
        case 'stop':send('stop');toast('Stopping scan…');return;
        case 'coverage':return coverage();
        case 'cat':
            if(+v===6)return coverage();
            if(+v===7)return show('Free space','<p>At scan time, Windows reported '+size(current().volume.available)+' available to you.</p>'+btn('go:Review','Review large items','review','btn primary'));
            reset();page='Explorer';filter='category';arg=v;break;
        case 'item':if(!findItem(v)?.dir)return detail(findItem(v));
        case 'open':reset();page='Explorer';parent=+v;break;
        case 'detail':return detail(findItem(v));
        case 'copy':return send('copy',selected.path);
        case 'reveal':return send('query','reveal',0,selected.id);
        case 'clear':return go('Explorer');
        case 'tab':{const original=parent;reset();tab=v;if(['Folders','Map'].includes(tab))parent=original;break}
        case 'sort':sort=sort===v?'-'+v:sort==='-'+v?v:v==='name'?v:'-'+v;offset=0;list=null;break;
        case 'prev':offset=Math.max(0,offset-100);list=null;break;
        case 'next':offset+=100;list=null;break;
        case 'ext':{const ext=list.items[+v].ext;reset();tab='File types';filter='ext';arg=ext;break}
        case 'config':page='Settings';config=v;break;
        case 'toggle':prefs[v]=!prefs[v];save();break;
        case 'clearHistory':return show('Clear saved history?','<p>This removes saved comparisons for all drives and folders. This cannot be undone.</p><div class="actions">'+btn('dismiss','Cancel')+btn('confirmClear','Clear history','','btn primary')+'</div>');
        case 'confirmClear':historyData=[];save();toast('Saved history cleared');break;
        case 'help':return show('Help & shortcuts','<p>Choose an NTFS drive or folder, then scan. Click a folder to open it. The information button shows size, location and related actions.</p>'+[['Search the current scan','Ctrl K'],['Rescan','F5'],['Settings','Ctrl ,'],['Close or clear search','Esc'],['Help','?']].map(([n,k])=>'<div class="spread group"><span>'+n+'</span><kbd>'+k+'</kbd></div>').join('')+'<div class="actions">'+btn('config:About','About ORBIT','info')+'</div>');
    }
    render(true)
}
document.addEventListener('click',e=>{
    if(e.target===modal){const r=modal.getBoundingClientRect();if(e.clientX<r.left||e.clientX>r.right||e.clientY<r.top||e.clientY>r.bottom)modal.close();return}
    const target=e.target.closest('[data-a]');
    if(target)action(target.dataset.a);else if(!side.contains(e.target))document.body.classList.remove('open')
});
document.addEventListener('change',e=>{
    const k=e.target.dataset.choice,v=e.target.value;if(!k)return;
    if(k==='min'){min=+v;offset=0;list=null}
    else if(k==='compare')compare=+v;
    else if(k==='delta')changeFilter=+v;
    else{prefs[k]=v;if(k==='unit')min=0;save()}
    render()
});
document.addEventListener('submit',e=>{
    e.preventDefault();
    if(!current()){toast('Scan a drive or folder first.');return}
    const q=$('#q').value.trim();reset();page='Explorer';
    if(q){filter='search';query=arg=q}
    render(true)
});
document.addEventListener('keydown',e=>{
    if(modal.open)return;
    if(e.ctrlKey&&e.key.toLowerCase()==='k'){e.preventDefault();$('#q').focus();$('#q').select()}
    else if(e.key==='Escape'){document.body.classList.remove('open');if(filter)go('Explorer');else{$('#q').value='';$('#q').blur()}}
    else if(e.ctrlKey&&e.key===','){e.preventDefault();go('Settings')}
    else if(e.key==='F5'){e.preventDefault();scan()}
    else if(e.key==='?'&&e.target.tagName!=='INPUT')action('help')
});
matchMedia('(prefers-color-scheme: dark)').addEventListener('change',()=>{if(prefs.theme==='System')render()});
window.chrome.webview.addEventListener('message',e=>{
    const x=e.data;
    switch(x.event){
        case 'init':
            smoke=x.smoke;
            try{
                const data=JSON.parse(x.state||'{}');
                for(const k of Object.keys(prefs))if(typeof data.prefs?.[k]===typeof prefs[k])prefs[k]=data.prefs[k];
                if(Array.isArray(data.historyData))historyData=data.historyData.filter(s=>s&&typeof s.key==='string'&&Array.isArray(s.rows))
            }catch{toast('Could not read settings. Defaults restored.')}
            break;
        case 'drives':
            drives=x.items;
            if(!drive&&drives.length){drive=drives[0].key;active=disk().root}
            render();
            if(smoke&&!busy&&!report)send('capture','first');
            break;
        case 'start':
            if(modal.open)modal.close();
            busy=true;scanEngine=x.engine;active=x.scope;drive=active[0].toUpperCase();stats=null;report=null;error='';go('Overview');break;
        case 'progress':stats=x;progress();break;
        case 'done':
            busy=false;report={...x,date:now(),engine:scanEngine,stamp:Date.now()};
            active=x.scope;compare=1;snapshot(report);go('Overview');
            if(smoke)send('capture','overview');
            break;
        case 'rows':
            if(x.request!==seq)return;
            list=x;render();
            if(smoke){
                if(!x.count||!main.querySelector('.tr'))send('fail');
                else send('capture','explorer')
            }
            break;
        case 'captured':
            if(x.message==='first')scan('test');
            if(x.message==='overview')go('Explorer');
            if(x.message==='explorer'){prefs.theme='Dark';go('Settings');send('capture','dark')}
            if(x.message==='dark')send('pass');
            break;
        case 'notice':toast(x.message);break;
        case 'error':busy=false;error=x.message;report=null;go('Overview');if(smoke)send('fail');break;
    }
});
send('ready');
