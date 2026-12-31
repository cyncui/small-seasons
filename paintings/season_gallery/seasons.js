'use strict';
const seasons = [
  [11,'mar 26–30','櫻始開','first cherry blossoms'],
  [19,'may 5–9','蛙始鳴','frogs begin to sing'],
  [29,'jun 27 – jul 1','菖蒲華','irises in bloom'],
  [39,'aug 18–22','蒙霧升降','the mist rolls in'],
  [52,'oct 23–27','霜始降','first frost'],
  [54,'nov 2–6','楓蔦黄','maple and ivy turn gold'],
  [59,'nov 27 – dec 1','朔風払葉','the north wind takes the leaves'],
  [66,'jan 1–4','雪下出麦','wheat stirs beneath snow']
];
const $ = s => document.querySelector(s);
const sides = [...document.querySelectorAll('select')];
let scene='cedar', current=5, pinned=6, comparing=false, revision=0;
const path = i => scene+'/'+seasons[i][0]+'.png';
const tabs = seasons.map(([,date,,title],i)=>{
  const button=document.createElement('button');
  button.innerHTML='<img alt=""><span><b>'+date+'</b>'+title+'</span>';
  button.onclick=()=>selectSeason(i);
  $('nav').append(button);
  for(const side of sides)side.add(new Option(date+' · '+title,i));
  return button;
});
function selectSeason(i){
  if(i===pinned)pinned=current;
  current=i;
  display();
}
function landscape(which){
  scene=which;
  for(const id of ['cedar','pond'])$('#'+id).setAttribute('aria-pressed',scene===id);
  tabs.forEach((t,i)=>t.firstChild.src='thumbs/'+which+seasons[i][0]+'.jpg');
  display();
}
function display(){
  const [number,date,kanji,title]=seasons[current];
  const request=++revision;
  $('#meta').textContent='kō '+number+'　/　'+date+'　·　';
  const jp=document.createElement('span');
  jp.lang='ja'; jp.textContent=kanji;
  $('#meta').append(jp);
  $('#name').textContent=title;
  tabs.forEach((button,i)=>{
    button.setAttribute('aria-pressed',i===current);
    button.tabIndex=i===current?0:-1;
  });
  sides[0].value=pinned;
  sides[1].value=current;
  $('#compare').setAttribute('aria-pressed',comparing);
  $('#compare').textContent=comparing?'done':'compare';
  $('#pair').hidden=!comparing;
  $('#left').hidden=$('#divider').hidden=$('#bar').hidden=!comparing;
  $('#save').href=path(current);
  $('#save').download=scene+'-'+number+'.png';
  $('#save').textContent=comparing?'save right ↓':'save png ↓';
  $('#error').hidden=true;
  $('#art').setAttribute('aria-busy','true');
  const loads=(comparing?[[current,'right'],[pinned,'left']]:[[current,'right']]).map(([i,id])=>{
    const img=new Image();
    img.src=path(i);
    img.alt=(scene==='cedar'?'cedar bank':'pond')+' · '+seasons[i][3];
    img.id=id;
    return img.decode().then(()=>img);
  });
  Promise.all(loads).then(images=>{
    if(request!==revision)return;
    images.forEach(img=>$('#'+img.id).replaceWith(img));
    $('#art').setAttribute('aria-busy','false');
  }).catch(()=>{
    if(request!==revision)return;
    $('#art').setAttribute('aria-busy','false');
    $('#error').hidden=false;
    $('#save').removeAttribute('href');
  });
}
$('#pond').onclick=()=>landscape('pond');
$('#cedar').onclick=()=>landscape('cedar');
$('#compare').onclick=()=>{
  comparing=!comparing;
  if(comparing){
    pinned=current;
    current=(current+1)%seasons.length;
    $('#divider').value=50;
    position();
  }
  display();
};
sides[0].onchange=()=>{
  const i=Number(sides[0].value);
  if(i===current) current=pinned;
  pinned=i;
  display();
};
sides[1].onchange=()=>selectSeason(Number(sides[1].value));
function position(){
  $('#art').style.setProperty('--cut',$('#divider').value+'%');
}
$('#divider').oninput=position;
document.addEventListener('keydown',e=>{
  if(e.altKey||e.metaKey||e.ctrlKey||e.target.matches('input,select'))return;
  const step=['ArrowRight','ArrowDown'].includes(e.key)?1:['ArrowLeft','ArrowUp'].includes(e.key)?-1:0;
  if(!step)return;
  e.preventDefault();
  selectSeason((current+step+seasons.length)%seasons.length);
  if(e.target.closest('nav'))tabs[current].focus({preventScroll:true});
});
landscape('cedar');
