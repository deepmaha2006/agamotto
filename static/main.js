(function(){
'use strict';

/* ── BOOT ──────────────────────────────────────── */
function runBoot(){
  var still=matchMedia('(prefers-reduced-motion:reduce)').matches;
  var boot=document.getElementById('boot');
  if(!boot)return;
  if(still||typeof anime==='undefined'){boot.remove();initAll();return;}
  anime.timeline({easing:'cubicBezier(0.34,1.56,0.64,1)'})
    .add({targets:'#boot-eye',opacity:[0,1],scale:[.6,1],duration:600})
    .add({targets:'#boot-lbl',opacity:[0,1],translateY:[8,0],duration:400,easing:'cubicBezier(0.22,1,0.36,1)'},'-=200')
    .add({targets:'#boot-fill',width:['0%','100%'],duration:1100,easing:'cubicBezier(0.22,1,0.36,1)',
      update:function(a){
        var msgs=['Initializing AGAMOTTO...','Loading platform list...','Preparing scanners...','Ready.'];
        document.getElementById('boot-lbl').textContent=msgs[Math.min(3,Math.floor(a.progress/26))];
      }
    },'-=200')
    .add({targets:'#boot',opacity:[1,0],duration:420,easing:'cubicBezier(0.22,1,0.36,1)',delay:200,
      complete:function(){boot.remove();setTimeout(initAll,0);}
    });
}

/* ── WORLD MAP ─────────────────────────────────── */
function initWorld(){
  var canvas=document.getElementById('world-canvas');
  if(!canvas)return;
  var still=matchMedia('(prefers-reduced-motion:reduce)').matches;
  var ctx=canvas.getContext('2d');
  var w=0,h=0;
  var offscreen=null;
  var scanY=0;
  var paused=false;
  var rafId=null;
  var dots=[];

  function resize(){
    w=canvas.width=innerWidth;h=canvas.height=innerHeight;
    // Re-stamp the offscreen map at the new size
    if(offscreen){stampMap();}
    // Re-scatter dots in new bounds
    dots=Array.from({length:22},function(){
      return{x:Math.random()*w,y:Math.random()*h,r:Math.random()*1.8+.8,t:Math.random()*Math.PI*2,s:Math.random()*.4+.2};
    });
  }

  function stampMap(){
    // Render the static SVG into an offscreen canvas (once per resize)
    offscreen=document.createElement('canvas');
    offscreen.width=w;offscreen.height=h;
    var oc=offscreen.getContext('2d');
    var img=new Image();
    img.onload=function(){oc.drawImage(img,0,0,w,h);};
    img.src='/lib/world.svg';
  }

  function draw(){
    if(!paused){
      ctx.clearRect(0,0,w,h);
      if(offscreen)ctx.drawImage(offscreen,0,0);
      if(!still){
        scanY=(scanY+.5)%h;
        var sg=ctx.createLinearGradient(0,scanY-24,0,scanY+24);
        sg.addColorStop(0,'rgba(160,245,50,0)');sg.addColorStop(.5,'rgba(160,245,50,.08)');sg.addColorStop(1,'rgba(160,245,50,0)');
        ctx.fillStyle=sg;ctx.fillRect(0,scanY-24,w,48);
        dots.forEach(function(d){
          d.t+=d.s*.02;
          ctx.beginPath();ctx.arc(d.x+Math.sin(d.t)*10,d.y+Math.cos(d.t*.7)*7,d.r,0,Math.PI*2);
          ctx.fillStyle='rgba(160,245,50,.5)';ctx.fill();
        });
      }
    }
    rafId=requestAnimationFrame(draw);
  }

  // Pause when tab is hidden
  document.addEventListener('visibilitychange',function(){
    paused=document.hidden;
  });

  // Pause when canvas is scrolled out of view
  if('IntersectionObserver' in window){
    new IntersectionObserver(function(entries){
      paused=!entries[0].isIntersecting||document.hidden;
    },{threshold:0}).observe(canvas);
  }

  resize();
  stampMap();
  addEventListener('resize',resize);
  if(!still){
    draw();
  }else{
    // Static render only — no animation loop
    var img=new Image();
    img.onload=function(){ctx.drawImage(img,0,0,w,h);};
    img.src='/lib/world.svg';
  }
}

/* ── MASTER INIT ───────────────────────────────── */
function initAll(){
  [initWorld,initHero,initIris,initReveal,initStats,initPills,initStamps,initHeader,
   initHeroForm,initTabLinks,initScanTabs,populateCountrySelect,initValidation,initScanButtons,
   initStickers,loadStarCount,initCatFilter
  ].forEach(function(fn){
    try{fn();}catch(err){console.error('[init] '+fn.name+' failed:',err);}
  });
}

function initStickers(){
  var still=matchMedia('(prefers-reduced-motion:reduce)').matches;
  var stickers=document.querySelectorAll('.author-stz .sticker');
  if(!stickers.length)return;
  if(still){stickers.forEach(function(s){s.classList.add('stk-visible');});return;}
  if(!('IntersectionObserver' in window)){stickers.forEach(function(s){s.classList.add('stk-visible');});return;}
  var io=new IntersectionObserver(function(entries){
    entries.forEach(function(e){
      if(!e.isIntersecting)return;
      e.target.classList.add('stk-visible');
      io.unobserve(e.target);
    });
  },{threshold:.1,rootMargin:'0px 0px -40px 0px'});
  stickers.forEach(function(s){io.observe(s);});
}

/* ── HERO ENTRANCE ─────────────────────────────── */
function initHero(){
  var still=matchMedia('(prefers-reduced-motion:reduce)').matches;
  if(still||typeof anime==='undefined')return;
  anime.timeline({easing:'cubicBezier(0.22,1,0.36,1)'})
    .add({targets:'.word',translateY:['118%','0%'],opacity:[0,1],rotate:[4,0],duration:950,delay:anime.stagger(55,{start:100})})
    .add({targets:'.spin',scale:[0,1],opacity:[0,1],duration:900,easing:'cubicBezier(0.34,1.56,0.64,1)',delay:anime.stagger(90)},300)
    .add({targets:'.seal',scale:[0,1],rotate:[-130,0],opacity:[0,1],duration:1100,easing:'cubicBezier(0.34,1.56,0.64,1)'},400)
    .add({targets:'.eye-svg',scaleY:[.04,1],opacity:[0,1],transformOrigin:'50% 50%',duration:1200},1000)
    .add({targets:'.hero-below > *',translateY:[32,0],opacity:[0,1],duration:900,delay:anime.stagger(110)},650)
    ;
}

/* ── RING + SPIN ───────────────────────────────── */

/* ── IRIS FOLLOW ───────────────────────────────── */
function initIris(){
  var still=matchMedia('(prefers-reduced-motion:reduce)').matches;
  if(still)return;
  var eyeEl=document.querySelector('.eye-svg');
  var iris=document.querySelector('.iris');
  if(!eyeEl||!iris)return;
  iris.style.transition='transform .6s cubic-bezier(.22,1,.36,1)';
  addEventListener('pointermove',function(e){
    var r=eyeEl.getBoundingClientRect();
    var dx=e.clientX-(r.left+r.width/2),dy=e.clientY-(r.top+r.height/2);
    var dist=Math.hypot(dx,dy)||1,pull=Math.min(1,dist/320)*5.5;
    iris.style.transform='translate('+(dx/dist)*pull+'px,'+(dy/dist)*pull*.55+'px)';
  });
}

/* ── SCROLL REVEAL ─────────────────────────────── */
function initReveal(){
  var still=matchMedia('(prefers-reduced-motion:reduce)').matches;
  var els=document.querySelectorAll('.reveal');
  if(still||typeof anime==='undefined'){els.forEach(function(el){el.classList.add('visible');});return;}
  var io=new IntersectionObserver(function(entries){
    entries.forEach(function(e){
      if(!e.isIntersecting)return;
      anime({targets:e.target,translateY:[24,0],opacity:[0,1],duration:700,easing:'cubicBezier(0.22,1,0.36,1)',complete:function(){e.target.classList.add('visible');}});
      io.unobserve(e.target);
    });
  },{threshold:.12,rootMargin:'0px 0px -60px 0px'});
  els.forEach(function(el){io.observe(el);});
}

/* ── STATS ─────────────────────────────────────── */
function initStats(){
  var still=matchMedia('(prefers-reduced-motion:reduce)').matches;
  var sec=document.querySelector('.stats');
  if(!sec)return;
  var io=new IntersectionObserver(function(entries){
    if(!entries[0].isIntersecting)return;
    io.disconnect();
    document.querySelectorAll('.stat-num').forEach(function(el){
      var to=parseInt(el.dataset.to,10)||0;
      if(still||typeof anime==='undefined'){el.textContent=to;return;}
      anime({targets:el,innerHTML:[0,to],duration:1400,easing:'cubicBezier(0.22,1,0.36,1)',round:1});
    });
  },{threshold:.3});
  io.observe(sec);
}

/* ── PILLS ─────────────────────────────────────── */
var CATS=[
  {l:'SOCIAL',c:'pill-lime'},{l:'CODE',c:'pill-ink'},{l:'GAMING',c:'pill-white'},
  {l:'JOBS',c:'pill-lime'},{l:'SECURITY',c:'pill-ink'},{l:'EDUCATION',c:'pill-white'},
  {l:'PROFESSIONAL',c:'pill-lime'},{l:'FREELANCE',c:'pill-ink'},{l:'COMPETITIVE',c:'pill-white'},
  {l:'MUSIC',c:'pill-lime'},{l:'ART',c:'pill-ink'},{l:'VIDEO',c:'pill-white'},
  {l:'BLOGGING',c:'pill-lime'},{l:'FORUMS',c:'pill-ink'},{l:'SHOPPING',c:'pill-white'},
  {l:'FITNESS',c:'pill-lime'},{l:'LIFESTYLE',c:'pill-ink'},{l:'CREATOR',c:'pill-white'}
];
function initPills(){
  var pile=document.getElementById('pill-pile');
  if(!pile)return;
  CATS.forEach(function(cat){
    var el=document.createElement('div');
    el.className='pill '+cat.c;
    el.textContent=cat.l;
    el.setAttribute('role','listitem');
    el.style.transform='translateY(-360px) rotate('+(Math.random()-.5)*10+'deg)';
    el.style.opacity='0';
    pile.appendChild(el);
  });
  var still=matchMedia('(prefers-reduced-motion:reduce)').matches;
  var io=new IntersectionObserver(function(entries){
    if(!entries[0].isIntersecting)return;
    io.disconnect();
    var pills=document.querySelectorAll('.pill');
    if(still||typeof anime==='undefined'){
      pills.forEach(function(el){el.style.opacity='1';el.style.transform='rotate('+(Math.random()-.5)*8+'deg)';});
      return;
    }
    pills.forEach(function(el,i){
      var rot=(Math.random()-.5)*10;
      anime({targets:el,translateY:['-360px','0px'],opacity:[0,1],rotate:[rot*2,rot],duration:1100,easing:'cubicBezier(0.11,0.9,0.14,1)',delay:i*65});
    });
    pills.forEach(function(el){
      el.addEventListener('mouseenter',function(){
        var others=document.querySelectorAll('.pill');
        others.forEach(function(o){if(o!==el)anime({targets:o,opacity:.3,duration:200});});
        anime({targets:el,scale:1.1,rotate:0,duration:200,easing:'cubicBezier(0.34,1.56,0.64,1)'});
      });
      el.addEventListener('mouseleave',function(){
        var rot=(Math.random()-.5)*10;
        document.querySelectorAll('.pill').forEach(function(o){anime({targets:o,opacity:1,duration:200});});
        anime({targets:el,scale:1,rotate:rot,duration:350,easing:'cubicBezier(0.22,1,0.36,1)'});
      });
    });
  },{threshold:.2});
  io.observe(pile);
}

/* ── CARD STAMPS ───────────────────────────────── */
function initStamps(){
  var still=matchMedia('(prefers-reduced-motion:reduce)').matches;
  var grid=document.querySelector('.ways-grid');
  if(!grid||still||typeof anime==='undefined')return;
  var io=new IntersectionObserver(function(entries){
    if(!entries[0].isIntersecting)return;
    io.disconnect();
    anime.timeline({easing:'cubicBezier(0.34,1.56,0.64,1)'})
      .add({targets:'.way-card',scale:[1.08,1],translateY:['-14%','0%'],opacity:[0,1],duration:650,delay:anime.stagger(90),complete:function(){document.querySelectorAll('.way-card').forEach(function(c){c.style.transform='';c.style.opacity='';})}})
      .add({targets:'.ways-closing',opacity:[0,1],translateY:[20,0],duration:600,easing:'cubicBezier(0.22,1,0.36,1)'},'-=300');
  },{threshold:.15});
  io.observe(grid);
}

/* ── HEADER ────────────────────────────────────── */
function initHeader(){
  var hdr=document.getElementById('hdr');
  addEventListener('scroll',function(){hdr.classList.toggle('scrolled',scrollY>60);},{passive:true});
}

/* ── TYPE DETECT ───────────────────────────────── */
function detectType(val){
  var v=val.trim();
  if(!v)return null;
  // Strip leading @ before type detection
  var noAt=v.replace(/^@+/,'');
  if(/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(noAt))return'email';
  var d=v.replace(/[\s().-]/g,'');
  if(/^\+?\d{7,15}$/.test(d))return'phone';
  if(/^(?=.{4,253}$)([a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,63}$/i.test(noAt))return'domain';
  return'username';
}
function parsePhoneHero(val){
  // For a full E.164 like +919829012345, extract dial code and local number
  var v=val.trim().replace(/[\s()-]/g,'');
  if(!v.startsWith('+'))return null;
  // Try longest match first against DIAL_CODES
  var best=null,bestLen=0;
  for(var i=0;i<DIAL_CODES.length;i++){
    var dial=DIAL_CODES[i][0],iso=DIAL_CODES[i][1];
    if(v.startsWith(dial)&&dial.length>bestLen){best={dial:dial,iso:iso,local:v.slice(dial.length)};bestLen=dial.length;}
  }
  return best;
}

/* ── HERO FORM ─────────────────────────────────── */
function initHeroForm(){
  var form=document.getElementById('hero-form');
  var inp=document.getElementById('search-inp');
  if(!form||!inp)return;
  function setPills(type,isErr){
    document.querySelectorAll('.tpill').forEach(function(p){
      p.classList.toggle('active',!isErr&&p.dataset.type===type);
      p.classList.toggle('err',!!isErr);
    });
  }
  inp.addEventListener('input',function(){
    var t=detectType(inp.value);
    setPills(t,inp.value.trim()&&!t);
  });
  form.addEventListener('submit',function(e){
    e.preventDefault();
    var val=inp.value.trim().replace(/^\s*@+/,'');
    if(!val){inp.focus();return;}
    var type=detectType(val);
    if(!type){setPills(null,true);inp.focus();inp.classList.add('input-error');setTimeout(function(){inp.classList.remove('input-error');},400);return;}
    setPills(type,false);
    switchTab(type);
    var scanVal=val;
    if(type==='phone'){
      var parsed=parsePhoneHero(val);
      if(parsed){
        // Auto-select country and fill local number
        var sel=document.getElementById('inp-country-sel');
        if(sel){
          for(var oi=0;oi<sel.options.length;oi++){
            if(sel.options[oi].value.startsWith(parsed.dial+'|')){sel.selectedIndex=oi;break;}
          }
        }
        var pi=document.getElementById('inp-phone');
        if(pi)pi.value=parsed.local;
        scanVal=parsed.dial+parsed.local;
      }else{
        var pi2=document.getElementById('inp-phone');
        if(pi2)pi2.value=val;
      }
    } else {
      var ti=document.getElementById('inp-'+type);
      if(ti)ti.value=val;
    }
    document.getElementById('scanner').scrollIntoView({behavior:'smooth',block:'start'});
    setTimeout(function(){startScan(type,scanVal);},600);
  });
}

/* ── TAB LINKS ─────────────────────────────────── */
function initTabLinks(){
  document.querySelectorAll('[data-tab]').forEach(function(el){
    if(el.classList.contains('scan-tab'))return;
    el.addEventListener('click',function(){switchTab(el.dataset.tab);});
  });
}

/* ── SCANNER TABS ──────────────────────────────── */
function initScanTabs(){
  document.querySelectorAll('.scan-tab').forEach(function(tab){
    tab.addEventListener('click',function(){switchTab(tab.dataset.tab);});
  });
}
function switchTab(tab){
  document.querySelectorAll('.scan-tab').forEach(function(t){
    t.classList.toggle('active',t.dataset.tab===tab);
    t.setAttribute('aria-selected',String(t.dataset.tab===tab));
  });
  document.querySelectorAll('.scan-panel').forEach(function(p){
    var active=p.id==='panel-'+tab;
    p.classList.toggle('active',active);
    p.hidden=!active;
  });
  if(typeof anime!=='undefined'){
    var panel=document.getElementById('panel-'+tab);
    if(panel)anime({targets:panel,opacity:[0,1],translateX:[12,0],duration:320,easing:'cubicBezier(0.22,1,0.36,1)'});
  }
}

/* ── CATEGORY FILTER ───────────────────────────── */
function initCatFilter(){
  var sel=document.getElementById('cat-filter');if(!sel)return;
  sel.addEventListener('change',function(){
    var cat=sel.value;
    var wrap=document.getElementById('results-content');if(!wrap)return;
    Array.from(wrap.children).forEach(function(card){
      var c=card.dataset.cat||'';
      card.style.display=(cat===''||c===cat)?'':'none';
    });
  });
}

/* ── SCAN BUTTONS ──────────────────────────────── */
function initScanButtons(){
  [['btn-username','username','inp-username'],['btn-email','email','inp-email'],['btn-phone','phone','inp-phone'],['btn-domain','domain','inp-domain']].forEach(function(row){
    var btnId=row[0],type=row[1],inpId=row[2];
    var btn=document.getElementById(btnId),inp=document.getElementById(inpId);
    if(!btn||!inp)return;
    function doScan(){
      var raw=inp.value.trim();
      if(!raw)return;
      if(!validateField(type)){
        var h=document.getElementById('hint-'+type);
        if(h){h.className='inp-hint err';}
        inp.classList.add('input-error');
        setTimeout(function(){inp.classList.remove('input-error');},600);
        return;
      }
      var val=sanitizeInput(type,raw);
      if(!val){var h2=document.getElementById('hint-'+type);if(h2){h2.className='inp-hint err';h2.textContent='Input rejected: unsafe characters detected.';}return;}
      /* Phone: prepend dial code */
      if(type==='phone'){
        var sel=document.getElementById('inp-country-sel');
        var dial=(sel&&sel.value?sel.value.split('|')[0]:'+1');
        val=dial+val.replace(/^0+/,'');
      }
      startScan(type,val);
    }
    btn.addEventListener('click',doScan);
    inp.addEventListener('keydown',function(e){if(e.key==='Enter')doScan();});
  });
}

/* ── COUNTRY DIAL CODES ────────────────────────── */
var DIAL_CODES=[
  ['+1','US','United States'],['+1','CA','Canada'],['+7','RU','Russia'],['+7','KZ','Kazakhstan'],
  ['+20','EG','Egypt'],['+27','ZA','South Africa'],['+30','GR','Greece'],['+31','NL','Netherlands'],
  ['+32','BE','Belgium'],['+33','FR','France'],['+34','ES','Spain'],['+36','HU','Hungary'],
  ['+39','IT','Italy'],['+40','RO','Romania'],['+41','CH','Switzerland'],['+43','AT','Austria'],
  ['+44','GB','United Kingdom'],['+45','DK','Denmark'],['+46','SE','Sweden'],['+47','NO','Norway'],
  ['+48','PL','Poland'],['+49','DE','Germany'],['+51','PE','Peru'],['+52','MX','Mexico'],
  ['+53','CU','Cuba'],['+54','AR','Argentina'],['+55','BR','Brazil'],['+56','CL','Chile'],
  ['+57','CO','Colombia'],['+58','VE','Venezuela'],['+60','MY','Malaysia'],['+61','AU','Australia'],
  ['+62','ID','Indonesia'],['+63','PH','Philippines'],['+64','NZ','New Zealand'],['+65','SG','Singapore'],
  ['+66','TH','Thailand'],['+81','JP','Japan'],['+82','KR','South Korea'],['+84','VN','Vietnam'],
  ['+86','CN','China'],['+90','TR','Turkey'],['+91','IN','India'],['+92','PK','Pakistan'],
  ['+93','AF','Afghanistan'],['+94','LK','Sri Lanka'],['+95','MM','Myanmar'],['+98','IR','Iran'],
  ['+212','MA','Morocco'],['+213','DZ','Algeria'],['+216','TN','Tunisia'],['+218','LY','Libya'],
  ['+220','GM','Gambia'],['+221','SN','Senegal'],['+222','MR','Mauritania'],['+223','ML','Mali'],
  ['+224','GN','Guinea'],['+225','CI','Côte d\'Ivoire'],['+226','BF','Burkina Faso'],['+227','NE','Niger'],
  ['+228','TG','Togo'],['+229','BJ','Benin'],['+230','MU','Mauritius'],['+231','LR','Liberia'],
  ['+232','SL','Sierra Leone'],['+233','GH','Ghana'],['+234','NG','Nigeria'],['+235','TD','Chad'],
  ['+236','CF','Central African Rep.'],['+237','CM','Cameroon'],['+238','CV','Cape Verde'],
  ['+240','GQ','Equatorial Guinea'],['+241','GA','Gabon'],['+242','CG','Congo'],
  ['+243','CD','DR Congo'],['+244','AO','Angola'],['+245','GW','Guinea-Bissau'],
  ['+248','SC','Seychelles'],['+249','SD','Sudan'],['+250','RW','Rwanda'],['+251','ET','Ethiopia'],
  ['+252','SO','Somalia'],['+253','DJ','Djibouti'],['+254','KE','Kenya'],['+255','TZ','Tanzania'],
  ['+256','UG','Uganda'],['+257','BI','Burundi'],['+258','MZ','Mozambique'],['+260','ZM','Zambia'],
  ['+261','MG','Madagascar'],['+263','ZW','Zimbabwe'],['+264','NA','Namibia'],['+265','MW','Malawi'],
  ['+266','LS','Lesotho'],['+267','BW','Botswana'],['+268','SZ','Eswatini'],['+269','KM','Comoros'],
  ['+291','ER','Eritrea'],['+297','AW','Aruba'],['+298','FO','Faroe Islands'],['+299','GL','Greenland'],
  ['+350','GI','Gibraltar'],['+351','PT','Portugal'],['+352','LU','Luxembourg'],['+353','IE','Ireland'],
  ['+354','IS','Iceland'],['+355','AL','Albania'],['+356','MT','Malta'],['+357','CY','Cyprus'],
  ['+358','FI','Finland'],['+359','BG','Bulgaria'],['+370','LT','Lithuania'],['+371','LV','Latvia'],
  ['+372','EE','Estonia'],['+373','MD','Moldova'],['+374','AM','Armenia'],['+375','BY','Belarus'],
  ['+376','AD','Andorra'],['+377','MC','Monaco'],['+378','SM','San Marino'],['+380','UA','Ukraine'],
  ['+381','RS','Serbia'],['+382','ME','Montenegro'],['+385','HR','Croatia'],['+386','SI','Slovenia'],
  ['+387','BA','Bosnia & Herzegovina'],['+389','MK','North Macedonia'],['+420','CZ','Czech Republic'],
  ['+421','SK','Slovakia'],['+423','LI','Liechtenstein'],['+500','FK','Falkland Islands'],
  ['+501','BZ','Belize'],['+502','GT','Guatemala'],['+503','SV','El Salvador'],
  ['+504','HN','Honduras'],['+505','NI','Nicaragua'],['+506','CR','Costa Rica'],
  ['+507','PA','Panama'],['+509','HT','Haiti'],['+591','BO','Bolivia'],['+592','GY','Guyana'],
  ['+593','EC','Ecuador'],['+595','PY','Paraguay'],['+597','SR','Suriname'],['+598','UY','Uruguay'],
  ['+670','TL','Timor-Leste'],['+673','BN','Brunei'],['+675','PG','Papua New Guinea'],
  ['+676','TO','Tonga'],['+677','SB','Solomon Islands'],['+678','VU','Vanuatu'],['+679','FJ','Fiji'],
  ['+685','WS','Samoa'],['+686','KI','Kiribati'],['+687','NC','New Caledonia'],['+688','TV','Tuvalu'],
  ['+689','PF','French Polynesia'],['+691','FM','Micronesia'],['+692','MH','Marshall Islands'],
  ['+850','KP','North Korea'],['+852','HK','Hong Kong'],['+853','MO','Macau'],
  ['+855','KH','Cambodia'],['+856','LA','Laos'],['+880','BD','Bangladesh'],['+886','TW','Taiwan'],
  ['+960','MV','Maldives'],['+961','LB','Lebanon'],['+962','JO','Jordan'],['+963','SY','Syria'],
  ['+964','IQ','Iraq'],['+965','KW','Kuwait'],['+966','SA','Saudi Arabia'],['+967','YE','Yemen'],
  ['+968','OM','Oman'],['+970','PS','Palestine'],['+971','AE','UAE'],['+972','IL','Israel'],
  ['+973','BH','Bahrain'],['+974','QA','Qatar'],['+975','BT','Bhutan'],['+976','MN','Mongolia'],
  ['+977','NP','Nepal'],['+992','TJ','Tajikistan'],['+993','TM','Turkmenistan'],
  ['+994','AZ','Azerbaijan'],['+995','GE','Georgia'],['+996','KG','Kyrgyzstan'],['+998','UZ','Uzbekistan']
];

/* ── PHONE LENGTH RULES (local digits after dial code) ── */
var PHONE_LENGTHS={
  '+1':{min:10,max:10},'+7':{min:10,max:10},'+20':{min:10,max:10},
  '+27':{min:9,max:9},'+30':{min:10,max:10},'+31':{min:9,max:9},
  '+32':{min:8,max:9},'+33':{min:9,max:9},'+34':{min:9,max:9},
  '+36':{min:9,max:9},'+39':{min:6,max:11},'+40':{min:9,max:9},
  '+41':{min:9,max:9},'+43':{min:4,max:13},'+44':{min:10,max:10},
  '+45':{min:8,max:8},'+46':{min:7,max:9},'+47':{min:8,max:8},
  '+48':{min:9,max:9},'+49':{min:3,max:12},'+51':{min:9,max:9},
  '+52':{min:10,max:10},'+54':{min:10,max:11},'+55':{min:10,max:11},
  '+56':{min:9,max:9},'+57':{min:10,max:10},'+60':{min:9,max:10},
  '+61':{min:9,max:9},'+62':{min:5,max:12},'+63':{min:10,max:10},
  '+64':{min:8,max:10},'+65':{min:8,max:8},'+66':{min:9,max:9},
  '+81':{min:10,max:11},'+82':{min:9,max:10},'+84':{min:9,max:10},
  '+86':{min:11,max:11},'+90':{min:10,max:10},'+91':{min:10,max:10},
  '+92':{min:10,max:10},'+94':{min:9,max:9},'+95':{min:8,max:9},
  '+212':{min:9,max:9},'+213':{min:9,max:9},'+234':{min:10,max:10},
  '+254':{min:9,max:9},'+255':{min:9,max:9},'+256':{min:9,max:9},
  '+260':{min:9,max:9},'+263':{min:9,max:9},'+880':{min:10,max:10},
  '+886':{min:9,max:10},'+960':{min:7,max:7},'+961':{min:7,max:8},
  '+966':{min:9,max:9},'+971':{min:9,max:9},'+972':{min:9,max:9},
  '+973':{min:8,max:8},'+974':{min:8,max:8},'+975':{min:8,max:8},
  '+976':{min:8,max:8},'+977':{min:10,max:10},'+992':{min:9,max:9},
  '+993':{min:8,max:8},'+994':{min:9,max:9},'+995':{min:9,max:9},
  '+996':{min:9,max:9},'+998':{min:9,max:9}
};

function populateCountrySelect(){
  var sel=document.getElementById('inp-country-sel');
  if(!sel)return;
  sel.innerHTML='';
  DIAL_CODES.forEach(function(d){
    var o=document.createElement('option');
    o.value=d[0]+'|'+d[1];
    o.textContent=d[0]+' '+d[2]+' ('+d[1]+')';
    if(d[1]==='US')o.selected=true;
    sel.appendChild(o);
  });
  sel.addEventListener('change',function(){
    var parts=(sel.value||'').split('|');
    document.getElementById('inp-country').value=parts[1]||'US';
    validateField('phone');
  });
}

/* ── INPUT VALIDATION ──────────────────────────── */
var VALIDATORS={
  username:{
    re:/^[a-zA-Z0-9][a-zA-Z0-9._\-]{0,38}$/,
    hint:'Valid. Ready to scan.',
    bad:'Only letters, numbers, dots, underscores, hyphens. Must start with alphanumeric.'
  },
  email:{
    re:/^[a-zA-Z0-9._%+\-]+@[a-zA-Z0-9.\-]+\.[a-zA-Z]{2,}$/,
    hint:'Valid email.',
    bad:'Enter a valid email (user@domain.com). No quotes, semicolons, or slashes.'
  },
  phone:{
    re:/^\d{4,15}$/,
    hint:'Valid number.',
    bad:'Digits only. Length depends on selected country.'
  },
  domain:{
    re:/^(([a-zA-Z0-9]([a-zA-Z0-9\-]{0,61}[a-zA-Z0-9])?\.)+[a-zA-Z]{2,63}|(\d{1,3}\.){3}\d{1,3}|[a-fA-F0-9:]{3,45})$/,
    hint:'Valid domain.',
    bad:'Enter a valid domain (example.com). No protocol prefix needed.'
  }
};
var SQL_RE=/(\b(SELECT|INSERT|UPDATE|DELETE|DROP|CREATE|ALTER|EXEC|EXECUTE|UNION|CAST|CONVERT|DECLARE|FETCH|OPEN|CURSOR|KILL|SHUTDOWN|TRUNCATE)\b|--|\/\*|\*\/|;\s*\w|'\s*(OR|AND)\s*'|0x[0-9a-f]+)/gi;
var XSS_RE=/<[^>]*>|javascript:|data:[^,]+,|on\w+\s*=/gi;

function sanitizeInput(type,val){
  if(!val)return null;
  var v=val.trim();
  if(SQL_RE.test(v)||XSS_RE.test(v))return null;
  if(type==='domain'){v=v.replace(/^https?:\/\//i,'').replace(/\/.*$/,'').replace(/[^a-zA-Z0-9.\-:]/g,'');}
  if(type==='username'){v=v.replace(/^@+/,'').replace(/[^a-zA-Z0-9._\-]/g,'');}
  if(type==='email'){v=v.toLowerCase().replace(/[<>"';\\/]/g,'');}
  if(type==='phone'){v=v.replace(/\D/g,'');}
  return v||null;
}

function validateField(type){
  var inp=document.getElementById('inp-'+type);
  var hint=document.getElementById('hint-'+type);
  if(!inp||!hint)return true;
  var raw=inp.value;
  if(!raw){hint.className='inp-hint idle';return false;}
  var v=sanitizeInput(type,raw);
  if(!v){hint.className='inp-hint err';hint.textContent='Input contains unsafe characters. Remove quotes, semicolons, or HTML tags.';return false;}
  if(type==='phone'){
    var digits=v.replace(/\D/g,'');
    if(!digits||!/^\d+$/.test(v.replace(/^0+/,'').trim()||'0')){
      var donly=v.replace(/\D/g,'');
      if(donly.length===0){hint.className='inp-hint idle';return false;}
    }
    var psel=document.getElementById('inp-country-sel');
    var pdial=psel&&psel.value?psel.value.split('|')[0]:'+1';
    var prange=PHONE_LENGTHS[pdial]||{min:4,max:15};
    var digs=v.replace(/\D/g,'');
    if(!/^\d+$/.test(v)){hint.className='inp-hint err';hint.textContent='Digits only — no letters or symbols.';return false;}
    if(digs.length<prange.min){hint.className='inp-hint err';hint.textContent='Too short: need '+(prange.min===prange.max?prange.min:prange.min+'–'+prange.max)+' digits for '+pdial+' ('+digs.length+' entered)';return false;}
    if(digs.length>prange.max){hint.className='inp-hint err';hint.textContent='Too long: max '+(prange.min===prange.max?prange.max:prange.min+'–'+prange.max)+' digits for '+pdial+' ('+digs.length+' entered)';return false;}
    hint.className='inp-hint ok';hint.textContent='Valid: '+pdial+' '+digs;return true;
  }
  if(VALIDATORS[type]&&VALIDATORS[type].re.test(v)){hint.className='inp-hint ok';hint.textContent=VALIDATORS[type].hint;return true;}
  if(VALIDATORS[type]){hint.className='inp-hint err';hint.textContent=VALIDATORS[type].bad;return false;}
  return true;
}

function initValidation(){
  ['username','email','phone','domain'].forEach(function(t){
    var el=document.getElementById('inp-'+t);
    if(!el)return;
    if(t==='phone'){
      el.addEventListener('input',function(){
        var pos=el.selectionStart;
        var clean=el.value.replace(/\D/g,'');
        if(el.value!==clean){el.value=clean;try{el.setSelectionRange(pos,pos);}catch(e){}}
        if(clean)validateField('phone');else{var h=document.getElementById('hint-phone');if(h){h.className='inp-hint idle';h.textContent='Select country, enter local number (digits only).';}};
      });
      el.addEventListener('keydown',function(e){
        if(e.ctrlKey||e.metaKey||e.altKey)return;
        if(['Backspace','Delete','ArrowLeft','ArrowRight','ArrowUp','ArrowDown','Tab','Home','End'].indexOf(e.key)!==-1)return;
        if(!/^\d$/.test(e.key)){e.preventDefault();}
      });
      el.addEventListener('paste',function(e){
        e.preventDefault();
        var txt=(e.clipboardData||window.clipboardData).getData('text');
        var digits=txt.replace(/\D/g,'');
        var start=el.selectionStart,end=el.selectionEnd;
        el.value=el.value.slice(0,start)+digits+el.value.slice(end);
        validateField('phone');
      });
    } else {
      el.addEventListener('input',function(){if(el.value)validateField(t);else{var h=document.getElementById('hint-'+t);if(h){h.className='inp-hint idle';}}});
    }
  });
}

/* ── BROWSER PLATFORMS ─────────────────────────── */
/* helper: define a link-only platform entry */
var _lo=function(n,c,lf){return {name:n,cat:c,url:'x',check:function(){return false;},link:lf,linkOnly:true};};
var _se=function(n,s){return {name:n,cat:'DEV',url:'https://api.stackexchange.com/2.3/users?inname={u}&site='+s+'&pagesize=5',check:function(r,u){return r.items&&r.items.some(function(i){return i.display_name&&i.display_name.toLowerCase()===u.toLowerCase();});},link:function(r,u){var m=r.items&&r.items.find(function(i){return i.display_name&&i.display_name.toLowerCase()===u.toLowerCase();});return m?m.link:null;}};};
var PLATFORMS=[
/* ── VERIFIED API PLATFORMS ───────────────────────────────── */
/* CODE */
{name:'GitHub',cat:'CODE',url:'https://api.github.com/users/{u}',check:function(r){return r.login;},link:function(r){return r.html_url||null;}},
{name:'GitLab',cat:'CODE',url:'https://gitlab.com/api/v4/users?username={u}',check:function(r){return Array.isArray(r)&&r.length>0;},link:function(r){return Array.isArray(r)&&r[0]?r[0].web_url:null;}},
{name:'Bitbucket',cat:'CODE',url:'https://api.bitbucket.org/2.0/users/{u}',check:function(r){return r.username;},link:function(r){return r.links&&r.links.html?r.links.html.href:null;}},
{name:'Gitea.com',cat:'CODE',url:'https://gitea.com/api/v1/users/{u}',check:function(r){return r.login;},link:function(r){return r.html_url||null;}},
{name:'Codeberg',cat:'CODE',url:'https://codeberg.org/api/v1/users/{u}',check:function(r){return r.login;},link:function(r){return r.html_url||null;}},
{name:'HackerNews',cat:'CODE',url:'https://hacker-news.firebaseio.com/v0/user/{u}.json',check:function(r){return r&&r.id;},link:function(r){return r&&r.id?'https://news.ycombinator.com/user?id='+r.id:null;}},
{name:'Dev.to',cat:'CODE',url:'https://dev.to/api/users/by_username?url={u}',check:function(r){return r.id;},link:function(r){return r.username?'https://dev.to/'+r.username:null;}},
{name:'DockerHub',cat:'CODE',url:'https://hub.docker.com/v2/users/{u}/',check:function(r){return r.username;},link:function(r){return r.username?'https://hub.docker.com/u/'+r.username:null;}},
{name:'Codewars',cat:'CODE',url:'https://www.codewars.com/api/v1/users/{u}',check:function(r){return r.username;},link:function(r){return r.username?'https://www.codewars.com/users/'+r.username:null;}},
{name:'Codeforces',cat:'CODE',url:'https://codeforces.com/api/user.info?handles={u}',check:function(r){return r.status==='OK';},link:function(r){return r.result&&r.result[0]?'https://codeforces.com/profile/'+r.result[0].handle:null;}},
{name:'Exercism',cat:'CODE',url:'https://exercism.org/api/v2/profiles/{u}',check:function(r){return r.user;},link:function(r){return r.user?'https://exercism.org/profiles/'+r.user.handle:null;}},
{name:'Hashnode',cat:'CODE',url:'https://api.hashnode.com/',method:'POST',bodyFn:function(u){return JSON.stringify({query:'{user(username:"'+u+'"){username}}'});},check:function(r){return r.data&&r.data.user&&r.data.user.username;},link:function(r){return r.data&&r.data.user?'https://'+r.data.user.username+'.hashnode.dev':null;}},
{name:'Replit',cat:'CODE',url:'https://replit.com/data/profiles/{u}',check:function(r){return r.username;},link:function(r){return r.username?'https://replit.com/@'+r.username:null;}},
{name:'SourceHut',cat:'CODE',url:'https://meta.sr.ht/api/user/{u}',check:function(r){return r.name;},link:function(r){return r.name?'https://sr.ht/~'+r.name:null;}},
{name:'NPM',cat:'CODE',url:'https://registry.npmjs.org/-/user/org.couchdb.user:{u}',check:function(r){return r&&r.name;},link:function(r){return r&&r.name?'https://www.npmjs.com/~'+r.name:null;}},
{name:'RubyGems',cat:'CODE',url:'https://rubygems.org/api/v1/profiles/{u}.json',check:function(r){return r.handle;},link:function(r){return r.handle?'https://rubygems.org/profiles/'+r.handle:null;}},
{name:'Hex.pm',cat:'CODE',url:'https://hex.pm/api/users/{u}',check:function(r){return r.username;},link:function(r){return r.username?'https://hex.pm/users/'+r.username:null;}},
{name:'HuggingFace',cat:'CODE',url:'https://huggingface.co/api/users/{u}',check:function(r){return r.id||r.name;},link:function(r,u){return 'https://huggingface.co/'+u;}},
{name:'Scratch',cat:'CODE',url:'https://api.scratch.mit.edu/users/{u}/',check:function(r){return r.id&&r.username;},link:function(r){return r.username?'https://scratch.mit.edu/users/'+r.username:null;}},
{name:'Lobsters',cat:'CODE',url:'https://lobste.rs/u/{u}.json',check:function(r){return r.username;},link:function(r){return r.username?'https://lobste.rs/u/'+r.username:null;}},
{name:'WordPress',cat:'BLOGGING',url:'https://public-api.wordpress.com/rest/v1.1/users/{u}/',check:function(r){return r.ID;},link:function(r){return r.profile_URL||null;}},
/* SOCIAL */
{name:'Reddit',cat:'SOCIAL',url:'https://www.reddit.com/user/{u}/about.json',check:function(r){return r.data&&r.data.name;},link:function(r){return r.data&&r.data.name?'https://reddit.com/u/'+r.data.name:null;}},
{name:'Keybase',cat:'SOCIAL',url:'https://keybase.io/_/api/1.0/user/lookup.json?username={u}',check:function(r){return r.them&&r.them.length>0;},link:function(r){return r.them&&r.them[0]?'https://keybase.io/'+r.them[0].basics.username:null;}},
{name:'Gravatar',cat:'SOCIAL',url:'https://en.gravatar.com/{u}.json',check:function(r){return r.entry&&r.entry.length>0;},link:function(r){return r.entry&&r.entry[0]?r.entry[0].profileUrl||null:null;}},
{name:'Imgur',cat:'SOCIAL',url:'https://api.imgur.com/3/account/{u}',check:function(r){return r.data&&r.data.url;},link:function(r){return r.data&&r.data.url?'https://imgur.com/user/'+r.data.url:null;},headers:{'Authorization':'Client-ID 546c25a59c58ad7'}},
{name:'Bluesky',cat:'SOCIAL',url:'https://bsky.social/xrpc/com.atproto.identity.resolveHandle?handle={u}.bsky.social',check:function(r){return r.did;},link:function(r,u){return r.did?'https://bsky.app/profile/'+u+'.bsky.social':null;}},
{name:'Mastodon',cat:'SOCIAL',url:'https://mastodon.social/api/v1/accounts/lookup?acct={u}',check:function(r){return r.id&&r.username;},link:function(r){return r.url||null;}},
{name:'Lemmy',cat:'SOCIAL',url:'https://lemmy.world/api/v3/user?username={u}&limit=1',check:function(r){return r.person_view&&r.person_view.person&&r.person_view.person.name;},link:function(r){return r.person_view&&r.person_view.person?r.person_view.person.actor_id||null:null;}},
{name:'Wikipedia',cat:'SOCIAL',url:'https://en.wikipedia.org/w/api.php?action=query&list=users&ususers={u}&format=json&origin=*',check:function(r){return r.query&&r.query.users&&r.query.users[0]&&!r.query.users[0].missing;},link:function(r,u){return 'https://en.wikipedia.org/wiki/User:'+u;}},
{name:'Discogs',cat:'MUSIC',url:'https://api.discogs.com/users/{u}',check:function(r){return r.username;},link:function(r){return r.username?'https://www.discogs.com/user/'+r.username:null;}},
/* MUSIC */
{name:'Mixcloud',cat:'MUSIC',url:'https://api.mixcloud.com/{u}/',check:function(r){return r.key;},link:function(r){return r.url||null;}},
/* GAMING */
{name:'Lichess',cat:'GAMING',url:'https://lichess.org/api/user/{u}',check:function(r){return r.id;},link:function(r){return r.id?'https://lichess.org/@/'+r.id:null;}},
{name:'Chess.com',cat:'GAMING',url:'https://api.chess.com/pub/player/{u}',check:function(r){return r.url;},link:function(r){return r.url||null;}},
{name:'Roblox',cat:'GAMING',url:'https://users.roblox.com/v1/users/search?keyword={u}&limit=3',check:function(r,u){return r.data&&r.data.length>0&&r.data[0].name&&r.data[0].name.toLowerCase()===u.toLowerCase();},link:function(r){return r.data&&r.data[0]?'https://www.roblox.com/users/'+r.data[0].id+'/profile':null;}},
{name:'Minecraft',cat:'GAMING',url:'https://api.mojang.com/users/profiles/minecraft/{u}',check:function(r){return r.id&&r.name;},link:function(r){return r.name?'https://namemc.com/profile/'+r.name:null;}},
{name:'Speedrun.com',cat:'GAMING',url:'https://www.speedrun.com/api/v1/users?name={u}&max=1',check:function(r,u){return r.data&&r.data.some(function(x){return x.names&&(x.names.international||'').toLowerCase()===u.toLowerCase();});},link:function(r,u){var m=r.data&&r.data.find(function(x){return x.names&&(x.names.international||'').toLowerCase()===u.toLowerCase();});return m&&m.weblink?m.weblink:null;}},
/* EDUCATION */
{name:'Duolingo',cat:'EDUCATION',url:'https://www.duolingo.com/2017-06-30/users?username={u}',check:function(r){return r.users&&r.users.length>0;},link:function(r){return r.users&&r.users[0]?'https://www.duolingo.com/profile/'+r.users[0].username:null;}},
/* SECURITY */
{name:'TryHackMe',cat:'SECURITY',url:'https://tryhackme.com/api/user/exist/{u}',check:function(r){return r.exists===true||r.status==='found';},link:function(){return null;}},
/* Q&A / DEV */
{name:'StackOverflow',cat:'DEV',url:'https://api.stackexchange.com/2.3/users?inname={u}&site=stackoverflow&pagesize=5',check:function(r,u){return r.items&&r.items.some(function(i){return i.display_name&&i.display_name.toLowerCase()===u.toLowerCase();});},link:function(r,u){var m=r.items&&r.items.find(function(i){return i.display_name&&i.display_name.toLowerCase()===u.toLowerCase();});return m?m.link:null;}},
_se('AskUbuntu','askubuntu'),
_se('SuperUser','superuser'),
_se('ServerFault','serverfault'),
_se('MathSE','math'),
_se('PhysicsSE','physics'),
_se('Unix & Linux','unix'),
/* PASTEBIN no-cors */
{name:'Pastebin',cat:'SOCIAL',url:'https://pastebin.com/u/{u}',check:function(){return false;},link:function(){return null;},noCors:true},

/* ── LINK-ONLY PLATFORMS (manual check recommended) ─────── */
/* SOCIAL MEDIA */

_lo('Instagram','SOCIAL',function(r,u){return 'https://www.instagram.com/'+u+'/';}),
_lo('Facebook','SOCIAL',function(r,u){return 'https://www.facebook.com/'+u;}),
_lo('TikTok','SOCIAL',function(r,u){return 'https://www.tiktok.com/@'+u;}),
_lo('Snapchat','SOCIAL',function(r,u){return 'https://www.snapchat.com/add/'+u;}),
_lo('Threads','SOCIAL',function(r,u){return 'https://www.threads.net/@'+u;}),
_lo('LinkedIn','PROFESSIONAL',function(r,u){return 'https://www.linkedin.com/in/'+u+'/';}),
_lo('Pinterest','SOCIAL',function(r,u){return 'https://www.pinterest.com/'+u+'/';}),
_lo('Tumblr','BLOGGING',function(r,u){return 'https://'+u+'.tumblr.com';}),
_lo('VK','SOCIAL',function(r,u){return 'https://vk.com/'+u;}),
_lo('OK.ru','SOCIAL',function(r,u){return 'https://ok.ru/'+u;}),
_lo('Telegram','SOCIAL',function(r,u){return 'https://t.me/'+u;}),
_lo('Clubhouse','SOCIAL',function(r,u){return 'https://www.clubhouse.com/@'+u;}),
_lo('Livejournal','BLOGGING',function(r,u){return 'https://'+u+'.livejournal.com';}),
_lo('Dreamwidth','BLOGGING',function(r,u){return 'https://'+u+'.dreamwidth.org';}),
_lo('Gab','SOCIAL',function(r,u){return 'https://gab.com/'+u;}),
_lo('Vero','SOCIAL',function(r,u){return 'https://www.vero.co/'+u;}),
_lo('Ello','SOCIAL',function(r,u){return 'https://ello.co/'+u;}),
_lo('Plurk','SOCIAL',function(r,u){return 'https://www.plurk.com/'+u;}),
_lo('MeWe','SOCIAL',function(r,u){return 'https://mewe.com/i/'+u;}),
_lo('Flipboard','SOCIAL',function(r,u){return 'https://flipboard.com/@'+u;}),
_lo('WeHeartIt','SOCIAL',function(r,u){return 'https://weheartit.com/'+u;}),
_lo('Mix','SOCIAL',function(r,u){return 'https://mix.com/'+u;}),
_lo('Minds','SOCIAL',function(r,u){return 'https://www.minds.com/'+u+'/';}),
_lo('Parler','SOCIAL',function(r,u){return 'https://parler.com/'+u;}),
/* VIDEO / STREAMING */
_lo('YouTube','VIDEO',function(r,u){return 'https://www.youtube.com/@'+u;}),
_lo('Vimeo','VIDEO',function(r,u){return 'https://vimeo.com/'+u;}),
_lo('Twitch','VIDEO',function(r,u){return 'https://www.twitch.tv/'+u;}),
_lo('Kick','VIDEO',function(r,u){return 'https://kick.com/'+u;}),
_lo('Rumble','VIDEO',function(r,u){return 'https://rumble.com/user/'+u;}),
_lo('Odysee','VIDEO',function(r,u){return 'https://odysee.com/@'+u;}),
_lo('Niconico','VIDEO',function(r,u){return 'https://www.nicovideo.jp/user/'+u;}),
_lo('Bilibili','VIDEO',function(r,u){return 'https://space.bilibili.com/'+u;}),
_lo('Floatplane','VIDEO',function(r,u){return 'https://www.floatplane.com/channel/'+u;}),
_lo('PeerTube','VIDEO',function(r,u){return 'https://peertube.tv/accounts/'+u;}),
/* GAMING */
_lo('Steam','GAMING',function(r,u){return 'https://steamcommunity.com/id/'+u;}),
_lo('Epic Games','GAMING',function(r,u){return 'https://www.epicgames.com/id/'+u+'/';}),
_lo('Battle.net','GAMING',function(r,u){return 'https://battle.net/'+u;}),
_lo('Origin/EA','GAMING',function(r,u){return 'https://www.ea.com/en/user/'+u;}),
_lo('itch.io','GAMING',function(r,u){return 'https://itch.io/profile/'+u;}),
_lo('GameJolt','GAMING',function(r,u){return 'https://gamejolt.com/@'+u;}),
_lo('CurseForge','GAMING',function(r,u){return 'https://www.curseforge.com/members/'+u+'/';}),
_lo('Newgrounds','GAMING',function(r,u){return 'https://'+u+'.newgrounds.com';}),
_lo('GameBanana','GAMING',function(r,u){return 'https://gamebanana.com/members/'+u;}),
_lo('Moddb','GAMING',function(r,u){return 'https://www.moddb.com/members/'+u;}),
_lo('IndieDB','GAMING',function(r,u){return 'https://www.indiedb.com/members/'+u;}),
_lo('Runescape','GAMING',function(r,u){return 'https://secure.runescape.com/m=hiscore_oldschool/hiscorepersonal.ws?user1='+u;}),
_lo('TrueAchievements','GAMING',function(r,u){return 'https://www.trueachievements.com/gamer/'+u;}),
_lo('Exophase','GAMING',function(r,u){return 'https://www.exophase.com/user/'+u+'/';}),
_lo('StreamElements','GAMING',function(r,u){return 'https://streamelements.com/'+u+'/overlay';}),
_lo('NameMC','GAMING',function(r,u){return 'https://namemc.com/profile/'+u;}),
/* MUSIC */
_lo('Spotify','MUSIC',function(r,u){return 'https://open.spotify.com/user/'+u;}),
_lo('SoundCloud','MUSIC',function(r,u){return 'https://soundcloud.com/'+u;}),
_lo('Last.fm','MUSIC',function(r,u){return 'https://www.last.fm/user/'+u;}),
_lo('Bandcamp','MUSIC',function(r,u){return 'https://'+u+'.bandcamp.com';}),
_lo('Audiomack','MUSIC',function(r,u){return 'https://audiomack.com/'+u;}),
_lo('ReverbNation','MUSIC',function(r,u){return 'https://www.reverbnation.com/'+u;}),
_lo('Deezer','MUSIC',function(r,u){return 'https://www.deezer.com/en/profile/'+u;}),
_lo('Tidal','MUSIC',function(r,u){return 'https://tidal.com/browse/profiles/'+u;}),
_lo('Soundclick','MUSIC',function(r,u){return 'https://www.soundclick.com/artist/default.cfm?bandID='+u;}),
_lo('BandLab','MUSIC',function(r,u){return 'https://www.bandlab.com/'+u;}),
_lo('MuseScore','MUSIC',function(r,u){return 'https://musescore.com/user/'+u;}),
_lo('Genius','MUSIC',function(r,u){return 'https://genius.com/'+u;}),
_lo('Beatstars','MUSIC',function(r,u){return 'https://www.beatstars.com/'+u;}),
_lo('Noisetrade','MUSIC',function(r,u){return 'https://noisetrade.com/'+u;}),
/* ART / CREATIVE */
_lo('Behance','ART',function(r,u){return 'https://www.behance.net/'+u;}),
_lo('Dribbble','ART',function(r,u){return 'https://dribbble.com/'+u;}),
_lo('DeviantArt','ART',function(r,u){return 'https://www.deviantart.com/'+u;}),
_lo('ArtStation','ART',function(r,u){return 'https://www.artstation.com/'+u;}),
_lo('Pixiv','ART',function(r,u){return 'https://www.pixiv.net/en/users/'+u;}),
_lo('Redbubble','ART',function(r,u){return 'https://www.redbubble.com/people/'+u;}),
_lo('Society6','ART',function(r,u){return 'https://society6.com/'+u;}),
_lo('Artfight','ART',function(r,u){return 'https://artfight.net/~'+u;}),
_lo('CGSociety','ART',function(r,u){return 'https://cgsociety.org/profile/'+u;}),
_lo('Renderosity','ART',function(r,u){return 'https://www.renderosity.com/users/'+u;}),
_lo('Zazzle','ART',function(r,u){return 'https://www.zazzle.com/store/'+u;}),
_lo('Threadless','ART',function(r,u){return 'https://www.threadless.com/'+u+'/';}),
_lo('Sketchfab','ART',function(r,u){return 'https://sketchfab.com/'+u;}),
_lo('VSCO','ART',function(r,u){return 'https://vsco.co/'+u+'/gallery';}),
_lo('500px','PHOTO',function(r,u){return 'https://500px.com/p/'+u;}),
_lo('Flickr','PHOTO',function(r,u){return 'https://www.flickr.com/people/'+u;}),
_lo('SmugMug','PHOTO',function(r,u){return 'https://'+u+'.smugmug.com';}),
_lo('Glass.photo','PHOTO',function(r,u){return 'https://glass.photo/'+u;}),
_lo('Pixelfed','PHOTO',function(r,u){return 'https://pixelfed.social/'+u;}),
/* CODE / DEV (link-only) */
_lo('CodePen','CODE',function(r,u){return 'https://codepen.io/'+u;}),
_lo('JSFiddle','CODE',function(r,u){return 'https://jsfiddle.net/user/'+u+'/';}),
_lo('CodeSandbox','CODE',function(r,u){return 'https://codesandbox.io/u/'+u;}),
_lo('Glitch','CODE',function(r,u){return 'https://glitch.com/@'+u;}),
_lo('Observable','CODE',function(r,u){return 'https://observablehq.com/@'+u;}),
_lo('Kaggle','CODE',function(r,u){return 'https://www.kaggle.com/'+u;}),
_lo('Codecademy','EDUCATION',function(r,u){return 'https://www.codecademy.com/profiles/'+u;}),
_lo('freeCodeCamp','EDUCATION',function(r,u){return 'https://www.freecodecamp.org/'+u;}),
_lo('StackBlitz','CODE',function(r,u){return 'https://stackblitz.com/@'+u;}),
_lo('Val.town','CODE',function(r,u){return 'https://www.val.town/'+u;}),
_lo('OpenHub','CODE',function(r,u){return 'https://www.openhub.net/accounts/'+u;}),
_lo('CodinGame','CODE',function(r,u){return 'https://www.codingame.com/profile/'+u;}),
_lo('Topcoder','CODE',function(r,u){return 'https://www.topcoder.com/members/'+u;}),
_lo('CodeProject','CODE',function(r,u){return 'https://www.codeproject.com/Members/'+u;}),
_lo('WakaTime','CODE',function(r,u){return 'https://wakatime.com/@'+u;}),
_lo('Sourcegraph','CODE',function(r,u){return 'https://sourcegraph.com/'+u;}),
_lo('HackerRank','CODE',function(r,u){return 'https://www.hackerrank.com/'+u;}),
_lo('CodeChef','CODE',function(r,u){return 'https://www.codechef.com/users/'+u;}),
_lo('AtCoder','CODE',function(r,u){return 'https://atcoder.jp/users/'+u;}),
_lo('SPOJ','CODE',function(r,u){return 'https://www.spoj.com/users/'+u+'/';}),
_lo('LeetCode','CODE',function(r,u){return 'https://leetcode.com/'+u+'/';}),
_lo('HackerEarth','CODE',function(r,u){return 'https://www.hackerearth.com/@'+u;}),
_lo('Peerlist','CODE',function(r,u){return 'https://peerlist.io/'+u;}),
_lo('Indie Hackers','CODE',function(r,u){return 'https://www.indiehackers.com/'+u;}),
_lo('Tableau Public','CODE',function(r,u){return 'https://public.tableau.com/profile/'+u;}),
/* PROFESSIONAL */
_lo('AngelList','PROFESSIONAL',function(r,u){return 'https://wellfound.com/u/'+u;}),
_lo('Product Hunt','PROFESSIONAL',function(r,u){return 'https://www.producthunt.com/@'+u;}),
_lo('Upwork','PROFESSIONAL',function(r,u){return 'https://www.upwork.com/freelancers/'+u;}),
_lo('Fiverr','PROFESSIONAL',function(r,u){return 'https://www.fiverr.com/'+u;}),
_lo('About.me','PROFESSIONAL',function(r,u){return 'https://about.me/'+u;}),
_lo('ResearchGate','PROFESSIONAL',function(r,u){return 'https://www.researchgate.net/profile/'+u;}),
_lo('Academia.edu','PROFESSIONAL',function(r,u){return 'https://independent.academia.edu/'+u;}),
_lo('SlideShare','PROFESSIONAL',function(r,u){return 'https://www.slideshare.net/'+u;}),
_lo('Crunchbase','PROFESSIONAL',function(r,u){return 'https://www.crunchbase.com/person/'+u;}),
_lo('Toptal','PROFESSIONAL',function(r,u){return 'https://www.toptal.com/resume/'+u;}),
_lo('Guru','PROFESSIONAL',function(r,u){return 'https://www.guru.com/freelancers/'+u;}),
_lo('PeoplePerHour','PROFESSIONAL',function(r,u){return 'https://www.peopleperhour.com/freelancer/'+u;}),
_lo('Xing','PROFESSIONAL',function(r,u){return 'https://www.xing.com/profile/'+u;}),
/* WRITING / BLOGGING */
_lo('Medium','BLOGGING',function(r,u){return 'https://medium.com/@'+u;}),
_lo('Substack','BLOGGING',function(r,u){return 'https://'+u+'.substack.com';}),
_lo('Ghost','BLOGGING',function(r,u){return 'https://'+u+'.ghost.io';}),
_lo('Wattpad','BLOGGING',function(r,u){return 'https://www.wattpad.com/user/'+u;}),
_lo('AO3','BLOGGING',function(r,u){return 'https://archiveofourown.org/users/'+u;}),
_lo('FanFiction.net','BLOGGING',function(r,u){return 'https://www.fanfiction.net/u/'+u;}),
_lo('Royal Road','BLOGGING',function(r,u){return 'https://www.royalroad.com/profile/'+u;}),
_lo('Blogger','BLOGGING',function(r,u){return 'https://'+u+'.blogspot.com';}),
_lo('Typepad','BLOGGING',function(r,u){return 'https://'+u+'.typepad.com';}),
_lo('Vocal.media','BLOGGING',function(r,u){return 'https://vocal.media/authors/'+u;}),
_lo('Write.as','BLOGGING',function(r,u){return 'https://write.as/'+u;}),
_lo('Newsbreak','BLOGGING',function(r,u){return 'https://www.newsbreak.com/'+u;}),
_lo('HubPages','BLOGGING',function(r,u){return 'https://hubpages.com/@'+u;}),
_lo('Mirror.xyz','BLOGGING',function(r,u){return 'https://mirror.xyz/'+u;}),
_lo('Publish0x','BLOGGING',function(r,u){return 'https://www.publish0x.com/'+u;}),
_lo('Steemit','BLOGGING',function(r,u){return 'https://steemit.com/@'+u;}),
_lo('Hive.blog','BLOGGING',function(r,u){return 'https://hive.blog/@'+u;}),
_lo('Blurt','BLOGGING',function(r,u){return 'https://blurt.blog/@'+u;}),
/* Q&A / FORUMS */
_lo('Quora','SOCIAL',function(r,u){return 'https://www.quora.com/profile/'+u;}),
_lo('Disqus','SOCIAL',function(r,u){return 'https://disqus.com/by/'+u+'/';}),
_lo('Brainly','EDUCATION',function(r,u){return 'https://brainly.com/app/profile/'+u;}),
_lo('Answers.com','SOCIAL',function(r,u){return 'https://www.answers.com/user/'+u;}),
_lo('Fandom','SOCIAL',function(r,u){return 'https://www.fandom.com/u/'+u;}),
_lo('Trello','CODE',function(r,u){return 'https://trello.com/'+u;}),
/* EDUCATION */
_lo('Khan Academy','EDUCATION',function(r,u){return 'https://www.khanacademy.org/profile/'+u;}),
_lo('Memrise','EDUCATION',function(r,u){return 'https://app.memrise.com/user/'+u+'/';}),
_lo('Brilliant','EDUCATION',function(r,u){return 'https://brilliant.org/profile/'+u+'/about/';}),
_lo('DataCamp','EDUCATION',function(r,u){return 'https://www.datacamp.com/profile/'+u;}),
_lo('Coursera','EDUCATION',function(r,u){return 'https://www.coursera.org/user/'+u;}),
/* LIFESTYLE / ENTERTAINMENT */
_lo('Goodreads','LIFESTYLE',function(r,u){return 'https://www.goodreads.com/'+u;}),
_lo('Letterboxd','LIFESTYLE',function(r,u){return 'https://letterboxd.com/'+u+'/';}),
_lo('MyFitnessPal','FITNESS',function(r,u){return 'https://www.myfitnesspal.com/profile/'+u;}),
_lo('Trakt.tv','LIFESTYLE',function(r,u){return 'https://trakt.tv/users/'+u;}),
_lo('Backloggd','GAMING',function(r,u){return 'https://www.backloggd.com/u/'+u+'/';}),
_lo('HowLongToBeat','GAMING',function(r,u){return 'https://howlongtobeat.com/user/'+u;}),
_lo('Rate Your Music','MUSIC',function(r,u){return 'https://rateyourmusic.com/~'+u;}),
_lo('Bookwyrm','LIFESTYLE',function(r,u){return 'https://bookwyrm.social/user/'+u;}),
_lo('LibraryThing','LIFESTYLE',function(r,u){return 'https://www.librarything.com/profile/'+u;}),
_lo('iCheckMovies','LIFESTYLE',function(r,u){return 'https://www.icheckmovies.com/profiles/'+u+'/';}),
_lo('BoardGameGeek','GAMING',function(r,u){return 'https://boardgamegeek.com/user/'+u;}),
_lo('Criticker','LIFESTYLE',function(r,u){return 'https://www.criticker.com/profile/'+u+'/';}),
_lo('Untappd','LIFESTYLE',function(r,u){return 'https://untappd.com/user/'+u;}),
_lo('Strava','FITNESS',function(r,u){return 'https://www.strava.com/athletes/'+u;}),
_lo('AllTrails','FITNESS',function(r,u){return 'https://www.alltrails.com/members/'+u;}),
_lo('Zwift','FITNESS',function(r,u){return 'https://www.zwift.com/athlete/'+u;}),
_lo('Peloton','FITNESS',function(r,u){return 'https://members.onepeloton.com/members/'+u+'/overview';}),
/* E-COMMERCE / CREATOR */
_lo('Etsy','SHOPPING',function(r,u){return 'https://www.etsy.com/people/'+u;}),
_lo('eBay','SHOPPING',function(r,u){return 'https://www.ebay.com/usr/'+u;}),
_lo('Poshmark','SHOPPING',function(r,u){return 'https://poshmark.com/closet/'+u;}),
_lo('Depop','SHOPPING',function(r,u){return 'https://www.depop.com/'+u+'/';}),
_lo('Patreon','CREATOR',function(r,u){return 'https://www.patreon.com/'+u;}),
_lo('Ko-fi','CREATOR',function(r,u){return 'https://ko-fi.com/'+u;}),
_lo('Buy Me a Coffee','CREATOR',function(r,u){return 'https://www.buymeacoffee.com/'+u;}),
_lo('OnlyFans','CREATOR',function(r,u){return 'https://onlyfans.com/'+u;}),
_lo('Gumroad','CREATOR',function(r,u){return 'https://'+u+'.gumroad.com';}),
_lo('Sellfy','CREATOR',function(r,u){return 'https://sellfy.com/'+u+'/';}),
_lo('Spring','CREATOR',function(r,u){return 'https://www.bonfire.com/store/'+u+'/';}),
_lo('Spreadshirt','CREATOR',function(r,u){return 'https://shop.spreadshirt.com/'+u;}),
_lo('Creative Market','ART',function(r,u){return 'https://creativemarket.com/'+u;}),
_lo('Kickstarter','CREATOR',function(r,u){return 'https://www.kickstarter.com/profile/'+u;}),
/* SECURITY */
_lo('HackerOne','SECURITY',function(r,u){return 'https://hackerone.com/'+u;}),
_lo('Bugcrowd','SECURITY',function(r,u){return 'https://bugcrowd.com/'+u;}),
_lo('Root-me','SECURITY',function(r,u){return 'https://www.root-me.org/'+u+'?lang=en';}),
_lo('HackTheBox','SECURITY',function(r,u){return 'https://app.hackthebox.com/users/'+u;}),
_lo('Pwn.college','SECURITY',function(r,u){return 'https://pwn.college/hacker/'+u+'/';}),
_lo('PentesterLab','SECURITY',function(r,u){return 'https://pentesterlab.com/profile/'+u;}),
_lo('YesWeHack','SECURITY',function(r,u){return 'https://yeswehack.com/hunters/'+u;}),
_lo('Intigriti','SECURITY',function(r,u){return 'https://app.intigriti.com/researcher/'+u;}),
_lo('CTFtime','SECURITY',function(r,u){return 'https://ctftime.org/user/'+u;}),
_lo('Synack','SECURITY',function(r,u){return 'https://www.synack.com/researchers/'+u+'/';}),
/* CRYPTO / WEB3 */
_lo('OpenSea','CRYPTO',function(r,u){return 'https://opensea.io/'+u;}),
_lo('Foundation.app','CRYPTO',function(r,u){return 'https://foundation.app/@'+u;}),
_lo('Rarible','CRYPTO',function(r,u){return 'https://rarible.com/user/'+u;}),
_lo('SuperRare','CRYPTO',function(r,u){return 'https://superrare.com/'+u;}),
_lo('Known Origin','CRYPTO',function(r,u){return 'https://knownorigin.io/'+u;}),
_lo('Galxe','CRYPTO',function(r,u){return 'https://galxe.com/'+u;}),
_lo('Farcaster','CRYPTO',function(r,u){return 'https://warpcast.com/'+u;}),
_lo('Lens Protocol','CRYPTO',function(r,u){return 'https://www.lens.xyz/u/'+u;}),
/* MISC LINK AGGREGATORS */
_lo('Linktree','SOCIAL',function(r,u){return 'https://linktr.ee/'+u;}),
_lo('Carrd','SOCIAL',function(r,u){return 'https://'+u+'.carrd.co';}),
_lo('Beacons.ai','SOCIAL',function(r,u){return 'https://beacons.ai/'+u;}),
_lo('Bio.link','SOCIAL',function(r,u){return 'https://bio.link/'+u;}),
_lo('AllMyLinks','SOCIAL',function(r,u){return 'https://allmylinks.com/'+u;}),
_lo('Campsite','SOCIAL',function(r,u){return 'https://campsite.bio/'+u;}),
_lo('Bento.me','SOCIAL',function(r,u){return 'https://bento.me/'+u;}),
/* REGIONAL */
_lo('Weibo','SOCIAL',function(r,u){return 'https://www.weibo.com/'+u;}),
_lo('Naver Blog','SOCIAL',function(r,u){return 'https://blog.naver.com/'+u;}),
_lo('Namu Wiki','SOCIAL',function(r,u){return 'https://namu.wiki/w/사용자:'+u;}),
_lo('AmebaBlogs','SOCIAL',function(r,u){return 'https://ameblo.jp/'+u+'/';}),
_lo('Renren','SOCIAL',function(r,u){return 'https://www.renren.com/'+u;}),
_lo('Xing (DE)','PROFESSIONAL',function(r,u){return 'https://www.xing.com/profile/'+u;}),
_lo('Naver Cafe','SOCIAL',function(r,u){return 'https://www.naver.com/'+u;}),
_lo('LINE','SOCIAL',function(r,u){return 'https://line.me/ti/p/~'+u;}),
_lo('Mixi','SOCIAL',function(r,u){return 'https://mixi.jp/'+u;}),
_lo('Cyworld','SOCIAL',function(r,u){return 'https://www.cy.com/'+u;}),
/* WORDPRESS & COMMUNITY */
_lo('WordPress.org','CODE',function(r,u){return 'https://profiles.wordpress.org/'+u+'/';}),
_lo('Drupal.org','CODE',function(r,u){return 'https://www.drupal.org/u/'+u;}),
_lo('Joomla','CODE',function(r,u){return 'https://community.joomla.org/'+u;}),
_lo('Ghost Dev','CODE',function(r,u){return 'https://forum.ghost.org/u/'+u;}),
/* ANIME / MANGA */
{name:'AniList',cat:'ANIME',url:'https://graphql.anilist.co',method:'POST',bodyFn:function(u){return JSON.stringify({query:'{User(name:"'+u.replace(/"/g,'')+'"){id name}}'});},check:function(r){return r.data&&r.data.User&&r.data.User.name;},link:function(r){return r.data&&r.data.User?'https://anilist.co/user/'+r.data.User.name:null;}},
{name:'Kitsu',cat:'ANIME',url:'https://kitsu.app/api/edge/users?filter[name]={u}',check:function(r,u){return r.data&&r.data.some(function(x){return x.attributes&&(x.attributes.name||'').toLowerCase()===u.toLowerCase();});},link:function(r,u){var m=r.data&&r.data.find(function(x){return x.attributes&&(x.attributes.name||'').toLowerCase()===u.toLowerCase();});return m?'https://kitsu.app/users/'+m.attributes.name:null;}},
_lo('MyAnimeList','ANIME',function(r,u){return 'https://myanimelist.net/profile/'+u;}),
_lo('Anime-Planet','ANIME',function(r,u){return 'https://www.anime-planet.com/users/'+u;}),
_lo('AniDB','ANIME',function(r,u){return 'https://anidb.net/user/'+u;}),
_lo('Crunchyroll','ANIME',function(r,u){return 'https://www.crunchyroll.com/user/'+u;}),
/* MASTODON INSTANCES (verified) */
{name:'Fosstodon',cat:'SOCIAL',url:'https://fosstodon.org/api/v1/accounts/lookup?acct={u}',check:function(r){return r.id&&r.username;},link:function(r){return r.url||null;}},
{name:'Infosec.exchange',cat:'SECURITY',url:'https://infosec.exchange/api/v1/accounts/lookup?acct={u}',check:function(r){return r.id&&r.username;},link:function(r){return r.url||null;}},
{name:'Hachyderm',cat:'SOCIAL',url:'https://hachyderm.io/api/v1/accounts/lookup?acct={u}',check:function(r){return r.id&&r.username;},link:function(r){return r.url||null;}},
/* OPEN SOURCE / FUNDING */
{name:'Open Collective',cat:'CODE',url:'https://opencollective.com/{u}/json',check:function(r){return r.slug||r.name;},link:function(r,u){return 'https://opencollective.com/'+u;}},
_lo('Gitcoin','CRYPTO',function(r,u){return 'https://gitcoin.co/'+u;}),
_lo('GitHub Sponsors','CODE',function(r,u){return 'https://github.com/sponsors/'+u;}),
/* GAMING (more) */
_lo('PSN Profiles','GAMING',function(r,u){return 'https://psnprofiles.com/'+u;}),
_lo('TrueTrophies','GAMING',function(r,u){return 'https://www.truetrophies.com/gamers/'+u;}),
_lo('Fortnite Tracker','GAMING',function(r,u){return 'https://fortnitetracker.com/profile/all/'+u;}),
_lo('Overbuff','GAMING',function(r,u){return 'https://www.overbuff.com/players/'+u;}),
_lo('Destiny Tracker','GAMING',function(r,u){return 'https://destinytracker.com/d2/profile/xbl/'+u+'/overview';}),
_lo('R6 Tracker','GAMING',function(r,u){return 'https://r6.tracker.network/r6siege/profile/xbl/'+u+'/overview';}),
_lo('CS Tracker','GAMING',function(r,u){return 'https://csstats.gg/player/'+u;}),
_lo('Warzone Tracker','GAMING',function(r,u){return 'https://cod.tracker.gg/warzone/profile/atvi/'+u+'/overview';}),
_lo('Nintendo Switch','GAMING',function(r,u){return 'https://www.nintendo.com/en-US/consumer/online/'+u;}),
_lo('Xbox Gamertag','GAMING',function(r,u){return 'https://account.xbox.com/en-US/gamertag/'+u;}),
/* PODCAST */
_lo('Podbean','PODCAST',function(r,u){return 'https://www.podbean.com/'+u;}),
_lo('Spreaker','PODCAST',function(r,u){return 'https://www.spreaker.com/user/'+u;}),
_lo('Podomatic','PODCAST',function(r,u){return 'https://'+u+'.podomatic.com';}),
_lo('Podchaser','PODCAST',function(r,u){return 'https://www.podchaser.com/creators/'+u;}),
/* FINANCE / PAYMENT (OSINT useful) */
_lo('CashApp','FINANCE',function(r,u){return 'https://cash.app/$'+u;}),
_lo('PayPal.me','FINANCE',function(r,u){return 'https://paypal.me/'+u;}),
_lo('Venmo','FINANCE',function(r,u){return 'https://venmo.com/u/'+u;}),
/* FOOD / RECIPES */
_lo('Cookpad','FOOD',function(r,u){return 'https://cookpad.com/en/user/'+u;}),
_lo('Food.com','FOOD',function(r,u){return 'https://www.food.com/people/'+u;}),
/* TRAVEL */
_lo('TripAdvisor','TRAVEL',function(r,u){return 'https://www.tripadvisor.com/members/'+u;}),
_lo('Couchsurfing','TRAVEL',function(r,u){return 'https://www.couchsurfing.com/people/'+u;}),
_lo('iOverlander','TRAVEL',function(r,u){return 'https://www.ioverlander.com/users/'+u;}),
/* NEWS / TECH MEDIA */
_lo('Slashdot','CODE',function(r,u){return 'https://slashdot.org/~'+u;}),
_lo('DZone','CODE',function(r,u){return 'https://dzone.com/users/'+u+'.html';}),
_lo('Hacker Noon','BLOGGING',function(r,u){return 'https://hackernoon.com/u/'+u;}),
/* MORE PROFESSIONAL */
_lo('Open Collective (link)','CODE',function(r,u){return 'https://opencollective.com/'+u;}),
_lo('ORCID','PROFESSIONAL',function(r,u){return 'https://orcid.org/'+u;}),
_lo('Google Scholar','PROFESSIONAL',function(r,u){return 'https://scholar.google.com/citations?user='+u;}),
_lo('SSRN','PROFESSIONAL',function(r,u){return 'https://papers.ssrn.com/sol3/cf_dev/AbsByAuth.cfm?per_id='+u;}),
/* MORE SOCIAL */
_lo('Amino','SOCIAL',function(r,u){return 'https://aminoapps.com/u/'+u;}),
_lo('MobyGames','GAMING',function(r,u){return 'https://www.mobygames.com/user/sheet/userId,'+u+'/';}),
_lo('Kongregate','GAMING',function(r,u){return 'https://www.kongregate.com/accounts/'+u;}),
_lo('Newgrounds (NG)','ART',function(r,u){return 'https://'+u+'.newgrounds.com';}),
/* MORE ART / CREATIVE */
_lo('ArtBreeder','ART',function(r,u){return 'https://www.artbreeder.com/'+u;}),
_lo('Vgen','ART',function(r,u){return 'https://vgen.co/'+u;}),
_lo('Ko-fi Art','ART',function(r,u){return 'https://ko-fi.com/'+u;}),
_lo('Cara.app','ART',function(r,u){return 'https://cara.app/'+u;}),
/* MORE CODE */
_lo('JSitor','CODE',function(r,u){return 'https://jsitor.com/u/'+u;}),
_lo('Repl.it','CODE',function(r,u){return 'https://replit.com/@'+u;}),
_lo('Codestats','CODE',function(r,u){return 'https://codestats.net/users/'+u;}),
/* STREAMING / CONTENT */
_lo('Rumble (channel)','VIDEO',function(r,u){return 'https://rumble.com/c/'+u;}),
_lo('Brighteon','VIDEO',function(r,u){return 'https://www.brighteon.com/channels/'+u;}),
_lo('Peertube (social.coop)','VIDEO',function(r,u){return 'https://social.coop/@'+u;}),
/* MORE EDUCATION */
_lo('Pluralsight','EDUCATION',function(r,u){return 'https://app.pluralsight.com/profile/'+u;}),
_lo('Treehouse','EDUCATION',function(r,u){return 'https://teamtreehouse.com/'+u;}),
_lo('edX','EDUCATION',function(r,u){return 'https://www.edx.org/u/'+u;}),
_lo('Udacity','EDUCATION',function(r,u){return 'https://www.udacity.com/user/'+u;}),
/* REGIONAL (more) */
_lo('Kakao Story','SOCIAL',function(r,u){return 'https://story.kakao.com/'+u;}),
_lo('Baidu Tieba','SOCIAL',function(r,u){return 'https://tieba.baidu.com/home/main/?id='+u;}),
_lo('Nate','SOCIAL',function(r,u){return 'https://www.nate.com/connect/user/profile/'+u;}),
/* PROFESSIONAL / NETWORKING */
_lo('XING','PROF',function(r,u){return 'https://www.xing.com/profile/'+u;}),
_lo('Viadeo','PROF',function(r,u){return 'https://www.viadeo.com/p/'+u;}),
_lo('Alignable','PROF',function(r,u){return 'https://www.alignable.com/users/'+u;}),
_lo('Wellfound','PROF',function(r,u){return 'https://wellfound.com/u/'+u;}),
_lo('Toptal','PROF',function(r,u){return 'https://www.toptal.com/resume/'+u;}),
/* CREATIVE / WRITING */
_lo('Vocal.media','BLOG',function(r,u){return 'https://vocal.media/creators/'+u;}),
_lo('Newsbreak','BLOG',function(r,u){return 'https://www.newsbreak.com/@'+u;}),
_lo('Blogger','BLOG',function(r,u){return 'https://www.blogger.com/profile/'+u;}),
_lo('Ghost','BLOG',function(r,u){return 'https://'+u+'.ghost.io';}),
_lo('Squarespace','BLOG',function(r,u){return 'https://'+u+'.squarespace.com';}),
_lo('WordPress.com','BLOG',function(r,u){return 'https://'+u+'.wordpress.com';}),
_lo('Tumblr','BLOG',function(r,u){return 'https://'+u+'.tumblr.com';}),
_lo('LiveJournal','BLOG',function(r,u){return 'https://'+u+'.livejournal.com';}),
_lo('Dreamwidth','BLOG',function(r,u){return 'https://'+u+'.dreamwidth.org';}),
_lo('Typepad','BLOG',function(r,u){return 'https://'+u+'.typepad.com';}),
/* COMMUNITY / FORUMS */
_lo('Indie Hackers','COMM',function(r,u){return 'https://www.indiehackers.com/'+u;}),
_lo('Product Hunt (profile)','COMM',function(r,u){return 'https://www.producthunt.com/@'+u;}),
_lo('Disqus','COMM',function(r,u){return 'https://disqus.com/by/'+u+'/';}),
_lo('Quora','COMM',function(r,u){return 'https://www.quora.com/profile/'+u;}),
_lo('WikiData','COMM',function(r,u){return 'https://www.wikidata.org/wiki/User:'+u;}),
_lo('Wikimedia Commons','COMM',function(r,u){return 'https://commons.wikimedia.org/wiki/User:'+u;}),
/* SUPPORT / DONATION */
_lo('Buy Me a Coffee','FUND',function(r,u){return 'https://www.buymeacoffee.com/'+u;}),
_lo('Open Collective (page)','FUND',function(r,u){return 'https://opencollective.com/'+u;}),
_lo('Liberapay','FUND',function(r,u){return 'https://liberapay.com/'+u;}),
_lo('Flattr','FUND',function(r,u){return 'https://flattr.com/@'+u;}),
_lo('Stripe Press','FUND',function(r,u){return 'https://press.stripe.com/'+u;}),
/* MUSIC / AUDIO (more) */
_lo('Audiomack','MUSIC',function(r,u){return 'https://audiomack.com/'+u;}),
_lo('Reverbnation','MUSIC',function(r,u){return 'https://www.reverbnation.com/'+u;}),
_lo('Mixcloud','MUSIC',function(r,u){return 'https://www.mixcloud.com/'+u+'/';}),
_lo('8tracks','MUSIC',function(r,u){return 'https://8tracks.com/'+u;}),
_lo('Deezer','MUSIC',function(r,u){return 'https://www.deezer.com/en/profile/'+u;}),
/* GAMING (more) */
_lo('Minecraft.net','GAME',function(r,u){return 'https://namemc.com/profile/'+u;}),
_lo('Hypixel Forums','GAME',function(r,u){return 'https://hypixel.net/members/'+u;}),
_lo('Maplestory Nexon','GAME',function(r,u){return 'https://maplestory.nexon.net/rankings/overall-ranking/all?reboot=0&character_name='+u;}),
_lo('Twitch Clips','GAME',function(r,u){return 'https://www.twitch.tv/'+u+'/clips';}),
_lo('GameFAQs','GAME',function(r,u){return 'https://gamefaqs.gamespot.com/community/'+u;}),
/* DEVELOPER (more) */
_lo('ReplIt','DEV',function(r,u){return 'https://replit.com/@'+u;}),
_lo('Hashnode','DEV',function(r,u){return 'https://hashnode.com/@'+u;}),
_lo('npm (profile)','DEV',function(r,u){return 'https://www.npmjs.com/~'+u;}),
_lo('Exercism','DEV',function(r,u){return 'https://exercism.org/profiles/'+u;}),
_lo('CodinGame','DEV',function(r,u){return 'https://www.codingame.com/profile/'+u;}),
_lo('Hackerearth','DEV',function(r,u){return 'https://www.hackerearth.com/@'+u;}),
_lo('Spoj','DEV',function(r,u){return 'https://www.spoj.com/users/'+u;}),
_lo('AtCoder','DEV',function(r,u){return 'https://atcoder.jp/users/'+u;}),
_lo('Codeforces (direct)','DEV',function(r,u){return 'https://codeforces.com/profile/'+u;}),
_lo('DMOJ','DEV',function(r,u){return 'https://dmoj.ca/user/'+u;}),
_lo('Kattis','DEV',function(r,u){return 'https://open.kattis.com/users/'+u;}),
_lo('UVa OJ','DEV',function(r,u){return 'https://uhunt.onlinejudge.org/id/'+u;}),
/* ART / DESIGN (more) */
_lo('Artfol','ART',function(r,u){return 'https://artfol.co/'+u;}),
_lo('Newgrounds','ART',function(r,u){return 'https://'+u+'.newgrounds.com';}),
_lo('Fur Affinity','ART',function(r,u){return 'https://www.furaffinity.net/user/'+u;}),
_lo('Weasyl','ART',function(r,u){return 'https://www.weasyl.com/~'+u;}),
_lo('Ello','ART',function(r,u){return 'https://ello.co/'+u;}),
_lo('VSCO','ART',function(r,u){return 'https://vsco.co/'+u+'/gallery';}),
_lo('500px','ART',function(r,u){return 'https://500px.com/p/'+u;}),
_lo('Unsplash','ART',function(r,u){return 'https://unsplash.com/@'+u;}),
_lo('Flickr','ART',function(r,u){return 'https://www.flickr.com/people/'+u+'/';}),
/* REGIONAL (more) */
_lo('Boosty','SOCIAL',function(r,u){return 'https://boosty.to/'+u;}),
_lo('Teletype.in','BLOG',function(r,u){return 'https://teletype.in/@'+u;}),
_lo('Habr','DEV',function(r,u){return 'https://habr.com/en/users/'+u+'/'}),
_lo('Plurk','SOCIAL',function(r,u){return 'https://www.plurk.com/'+u;}),
_lo('MeWe','SOCIAL',function(r,u){return 'https://mewe.com/i/'+u;}),
_lo('Mix.com','SOCIAL',function(r,u){return 'https://mix.com/'+u;}),
/* ── JOB / CAREER PLATFORMS ─────────────────────────── */
_lo('Unstop','JOBS',function(r,u){return 'https://unstop.com/u/'+u;}),
_lo('Devpost','JOBS',function(r,u){return 'https://devpost.com/'+u;}),
_lo('Indeed','JOBS',function(r,u){return 'https://www.indeed.com/people/'+u;}),
_lo('Glassdoor','JOBS',function(r,u){return 'https://www.glassdoor.com/members/'+u;}),
_lo('Naukri','JOBS',function(r,u){return 'https://www.naukri.com/mnjuser/profile?id='+u;}),
_lo('Internshala','JOBS',function(r,u){return 'https://internshala.com/student/'+u;}),
_lo('Handshake','JOBS',function(r,u){return 'https://app.joinhandshake.com/users/'+u;}),
_lo('Monster','JOBS',function(r,u){return 'https://www.monster.com/profile/'+u;}),
_lo('ZipRecruiter','JOBS',function(r,u){return 'https://www.ziprecruiter.com/profile/'+u;}),
_lo('Hired','JOBS',function(r,u){return 'https://hired.com/x/'+u;}),
_lo('RemoteOK','JOBS',function(r,u){return 'https://remoteok.com/@'+u;}),
_lo('Otta','JOBS',function(r,u){return 'https://otta.com/people/'+u;}),
_lo('Jobstreet','JOBS',function(r,u){return 'https://www.jobstreet.com/profile/'+u;}),
_lo('Naukrigulf','JOBS',function(r,u){return 'https://www.naukrigulf.com/profile/'+u;}),
_lo('Foundit','JOBS',function(r,u){return 'https://www.foundit.in/'+u;}),
_lo('Himalayas','JOBS',function(r,u){return 'https://himalayas.app/@'+u;}),
_lo('Contra','JOBS',function(r,u){return 'https://contra.com/'+u;}),
/* ── PROFESSIONAL TRAINING / LEARNING ────────────────── */
_lo('Udemy','EDUCATION',function(r,u){return 'https://www.udemy.com/user/'+u+'/';}),
_lo('Skillshare','EDUCATION',function(r,u){return 'https://www.skillshare.com/en/user/'+u;}),
_lo('Scrimba','EDUCATION',function(r,u){return 'https://scrimba.com/@'+u;}),
_lo('Alison','EDUCATION',function(r,u){return 'https://alison.com/learner/'+u;}),
_lo('Simplilearn','EDUCATION',function(r,u){return 'https://www.simplilearn.com/ice9/profiles/'+u;}),
_lo('MasterClass','EDUCATION',function(r,u){return 'https://www.masterclass.com/members/'+u;}),
_lo('SoloLearn','EDUCATION',function(r,u){return 'https://www.sololearn.com/en/profile/'+u;}),
_lo('LinkedIn Learning','EDUCATION',function(r,u){return 'https://www.linkedin.com/learning/instructors/'+u;}),
_lo('Mimo','EDUCATION',function(r,u){return 'https://getmimo.com/users/'+u;}),
_lo('Domestika','EDUCATION',function(r,u){return 'https://www.domestika.org/en/'+u;}),
_lo('Coursera Instructor','EDUCATION',function(r,u){return 'https://www.coursera.org/instructor/'+u;}),
_lo('Udacity (profile)','EDUCATION',function(r,u){return 'https://profiles.udacity.com/'+u;}),
_lo('The Odin Project','EDUCATION',function(r,u){return 'https://www.theodinproject.com/'+u;}),
/* ── SECURITY / CTF ──────────────────────────────────── */
_lo('CryptoHack','SECURITY',function(r,u){return 'https://cryptohack.org/user/'+u+'/';}),
_lo('PicoCTF','SECURITY',function(r,u){return 'https://play.picoctf.org/users/'+u;}),
_lo('VulnHub','SECURITY',function(r,u){return 'https://www.vulnhub.com/author/'+u+',';}),
_lo('CTFtime','SECURITY',function(r,u){return 'https://ctftime.org/team/'+u;}),
_lo('Pwnable.kr','SECURITY',function(r,u){return 'http://pwnable.kr/play.php';}),
_lo('ImmersiveLabs','SECURITY',function(r,u){return 'https://www.immersivelabs.com/users/'+u;}),
_lo('TCM Security','SECURITY',function(r,u){return 'https://academy.tcm-sec.com/u/'+u;}),
_lo('INE Learning','SECURITY',function(r,u){return 'https://my.ine.com/'+u;}),
/* ── FREELANCE / GIG ────────────────────────────────── */
_lo('Contra (freelance)','FREELANCE',function(r,u){return 'https://contra.com/'+u;}),
_lo('Malt','FREELANCE',function(r,u){return 'https://www.malt.com/profile/'+u;}),
_lo('Workana','FREELANCE',function(r,u){return 'https://www.workana.com/worker/'+u;}),
_lo('PeoplePerHour (p)','FREELANCE',function(r,u){return 'https://www.peopleperhour.com/freelancer/'+u;}),
_lo('ServiceScape','FREELANCE',function(r,u){return 'https://www.servicescape.com/'+u;}),
/* ── COMPETITIVE / HACKATHONS ───────────────────────── */
_lo('Unstop (competitions)','COMPETITIVE',function(r,u){return 'https://unstop.com/u/'+u;}),
_lo('MLH (hackathons)','COMPETITIVE',function(r,u){return 'https://mlh.io/hackers/'+u;}),
_lo('Major League Hacking','COMPETITIVE',function(r,u){return 'https://mlh.io/'+u;}),
_lo('CSES','COMPETITIVE',function(r,u){return 'https://cses.fi/user/'+u;}),
_lo('Project Euler','COMPETITIVE',function(r,u){return 'https://projecteuler.net/progress='+u;}),
_lo('CodeClimate','COMPETITIVE',function(r,u){return 'https://codeclimate.com/github/'+u;}),
];

/* ── SCAN ORCHESTRATOR ─────────────────────────── */
var _scanAbort=null,_scanTimer=null,_radarAnim=null;

async function startScan(type,value){
  if(_scanAbort)_scanAbort.abort();
  _scanAbort=new AbortController();
  resetUI();
  if(type==='phone'){showDisplay(false);browserScanPhone(value);return;}
  if(type==='email'){showDisplay(false);await browserScanEmail(value);return;}
  if(type==='domain'){showDisplay(false);await browserScanDomain(value);return;}
  showDisplay(true);
  await browserScan(value);
}

function resetUI(){
  document.getElementById('cnt-found').textContent='0';
  document.getElementById('cnt-scanned').textContent='0';
  document.getElementById('cnt-time').textContent='0';
  var qlc=document.getElementById('ql-count');if(qlc){qlc.textContent='0';qlc.dataset.n='0';}
  document.getElementById('progress-bar').style.width='0%';
  document.getElementById('scan-status-text').textContent='Initializing...';
  document.getElementById('results-content').innerHTML='';
  document.getElementById('platform-grid').innerHTML='';
  var sumEl=document.getElementById('scan-summary');if(sumEl){sumEl.hidden=true;sumEl.textContent='';}
  document.getElementById('quick-links-section').hidden=true;
  document.getElementById('quick-links-grid').innerHTML='';
  document.getElementById('results-wrapper').hidden=false;
  document.getElementById('terminal').hidden=true;
  document.getElementById('terminal').innerHTML='';
  document.getElementById('scanner').classList.remove('results-active');
  document.getElementById('scan-display').hidden=true;
}
function showDisplay(scrollNow){
  document.getElementById('scan-display').hidden=false;
  document.getElementById('platform-grid').hidden=false;
  startRadar();startTimer();
  if(scrollNow!==false)document.getElementById('results-wrapper').scrollIntoView({behavior:'smooth',block:'start'});
}
function finishDisplay(){
  // Keep scan-display visible so counts remain readable; just hide progress bar + spinner
  document.getElementById('platform-grid').hidden=true;
  document.getElementById('scanner').classList.add('results-active');
  // Show a compact summary in results header
  var status=document.getElementById('scan-status-text');
  var sumEl=document.getElementById('scan-summary');
  if(status&&sumEl){sumEl.textContent=status.textContent;sumEl.hidden=false;}
  document.getElementById('results-wrapper').scrollIntoView({behavior:'smooth',block:'start'});
}
function startRadar(){
  if(typeof anime==='undefined')return;
  if(_radarAnim)_radarAnim.pause();
  _radarAnim=anime({targets:'.radar-sweep',rotate:[0,360],duration:4000,easing:'linear',loop:true,transformOrigin:'100px 100px'});
}
function stopRadar(){if(_radarAnim){_radarAnim.pause();_radarAnim=null;}}
function startTimer(){
  if(_scanTimer)clearInterval(_scanTimer);
  var t0=Date.now();
  _scanTimer=setInterval(function(){document.getElementById('cnt-time').textContent=((Date.now()-t0)/1000).toFixed(1);},100);
}
function stopTimer(){if(_scanTimer){clearInterval(_scanTimer);_scanTimer=null;}}
function addBlip(){
  var g=document.getElementById('radar-blips');if(!g)return;
  var a=Math.random()*Math.PI*2,d=Math.random()*80+10;
  var dot=document.createElementNS('http://www.w3.org/2000/svg','circle');
  dot.setAttribute('cx',100+Math.cos(a)*d);dot.setAttribute('cy',100+Math.sin(a)*d);
  dot.setAttribute('r','3');dot.setAttribute('fill','#a0f532');dot.setAttribute('opacity','0');
  g.appendChild(dot);
  if(typeof anime!=='undefined')anime({targets:dot,opacity:[0,.9,0],r:[3,5,2],duration:1600,easing:'cubicBezier(0.22,1,0.36,1)',complete:function(){dot.remove();}});
  else setTimeout(function(){dot.remove();},1600);
}
async function browserScan(username){
  var verified=PLATFORMS.filter(function(p){return !p.linkOnly;});
  var linkOnly=PLATFORMS.filter(function(p){return p.linkOnly;});
  var total=verified.length,found=0,notFound=0,couldNotCheck=0,scanned=0;
  log('Scanning "'+username+'" — '+total+' platform checks via backend...','ok');
  document.getElementById('scan-status-text').textContent='Scanning '+username+'...';
  _tileIdx=0;
  verified.forEach(function(p){makeTile(p.name);setTile(p.name,'checking');});
  try{
    var ctrl=new AbortController();
    var to=setTimeout(function(){ctrl.abort();},55000);
    var res=await fetch('/api/username',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({username:username}),signal:ctrl.signal});
    clearTimeout(to);
    if(!res.ok)throw new Error('Backend error '+res.status);
    var data=await res.json();
    var results=data.results||[];
    // Sort: found first, then unverified, then not_found
    results.sort(function(a,b){
      var rank={found:0,unverified:1,not_found:2};
      return (rank[a.status]??2)-(rank[b.status]??2);
    });
    // Clear pre-rendered tiles and rebuild from backend results only
    document.getElementById('platform-grid').innerHTML='';_tileIdx=0;
    var seenNames=new Set();
    var catSet=new Set();
    results.forEach(function(r){
      if(!seenNames.has(r.name)){seenNames.add(r.name);makeTile(r.name);}
      if(r.cat)catSet.add(r.cat);
      scanned++;
      if(r.status==='found'){
        found++;setTile(r.name,'found');addBlip();
        addCard({platform:r.name,url:r.url,category:r.cat,found:true,username:username});
        log('✓ '+r.name+': found '+(r.url||username),'ok');
      }else if(r.status==='unverified'){
        couldNotCheck++;setTile(r.name,'unverified');
        if(r.url)addCard({platform:r.name,url:r.url,category:r.cat,found:false,unverified:true,_extra:r.reason||''});
        else if(r.reason)log('? '+r.name+': unverified — '+r.reason,'');
      }else{
        notFound++;setTile(r.name,'notfound');
      }
      updateCounts(found,scanned,total);
    });
    // Populate category filter
    populateCatFilter(catSet);
    // Profile links: skip platforms already shown as tiles
    linkOnly.forEach(function(p){
      if(!seenNames.has(p.name)){
        var lnk=p.link?p.link(null,username):null;
        if(lnk)addLinkPill(p.name,p.cat,lnk);
      }
    });
  }catch(e){
    log('Scan error: '+e.message,'err');
    verified.forEach(function(p){couldNotCheck++;setTile(p.name,'unverified');});
    // Show retry card on network failure
    var rc=document.getElementById('results-content');
    if(rc&&found===0){
      rc.innerHTML='<div class="result-card" style="text-align:center;padding:32px 24px">'+
        '<div style="font:600 14px var(--font-body);color:var(--risk);margin-bottom:12px">⚠ Scan failed: '+esc(e.message)+'</div>'+
        '<button class="btn btn-lime btn-sm" id="retry-btn-u">'+
          '<span class="flood"><i></i></span><span class="label">↺ Retry</span></button></div>';
      var _retryU=document.getElementById('retry-btn-u');
      if(_retryU){(function(u){_retryU.addEventListener('click',function(){startScan('username',u);});})(username);}
    }
  }
  stopRadar();stopTimer();
  var statusTxt=found+' found · '+notFound+' not found · '+couldNotCheck+' could not check';
  document.getElementById('scan-status-text').textContent=statusTxt;
  if(found===0&&notFound>0&&couldNotCheck<verified.length/2){
    var rc2=document.getElementById('results-content');
    if(rc2&&!rc2.children.length){
      rc2.innerHTML='<div class="result-card" style="text-align:center;padding:32px 24px;color:rgba(255,255,255,.5)">'+
        '<div style="font:600 32px var(--font-display);margin-bottom:12px;opacity:.25">?</div>'+
        '<div style="font:600 14px var(--font-body)">No public accounts found for "'+esc(username)+'"</div>'+
        '<div style="font:400 12px var(--font-body);margin-top:8px;opacity:.6">Tried '+notFound+' platforms — this username doesn\'t appear in any public index</div></div>';
    }
  }
  log('Scan complete: '+found+' found, '+notFound+' not found, '+couldNotCheck+' could not check for "'+username+'"','ok');
  finishDisplay();
}
function populateCatFilter(catSet){
  var sel=document.getElementById('cat-filter');if(!sel)return;
  var prev=sel.value;
  sel.innerHTML='<option value="">All categories</option>';
  Array.from(catSet).sort().forEach(function(c){
    var o=document.createElement('option');o.value=c;o.textContent=c;sel.appendChild(o);
  });
  if(prev)sel.value=prev;
}
function addLinkPill(name,cat,url){
  var section=document.getElementById('quick-links-section');
  if(section)section.hidden=false;
  var grid=document.getElementById('quick-links-grid');if(!grid)return;
  var a=document.createElement('a');
  a.className='quick-link-pill';a.href=url;a.target='_blank';a.rel='noopener noreferrer';
  a.setAttribute('title',esc(name)+' — click to verify');
  a.innerHTML='<span class="qcat">'+esc(cat||'?')+'</span><span class="qname">'+esc(name)+'</span><span class="qarrow" aria-hidden="true">↗</span>';
  grid.appendChild(a);
  var cnt=document.getElementById('ql-count');
  if(cnt){var n=parseInt(cnt.getAttribute('data-n')||'0')+1;cnt.setAttribute('data-n',n);cnt.textContent=n;}
}

/* ── BROWSER EMAIL SCAN ────────────────────────── */
async function browserScanEmail(email){
  var atIdx=email.indexOf('@');
  var user=email.slice(0,atIdx);
  var domain=email.slice(atIdx+1);
  var emailEnc=encodeURIComponent(email);
  var qEnc=encodeURIComponent('"'+email+'"');
  log('Email scan: "'+user+'" @ "'+domain+'"...','ok');
  document.getElementById('scan-status-text').textContent='Investigating '+email+'...';

  var verified=PLATFORMS.filter(function(p){return !p.linkOnly;});
  var linkOnly=PLATFORMS.filter(function(p){return p.linkOnly;});
  var emailTiles=[
    {name:'Gravatar',cat:'SOCIAL'},{name:'GitHub Email',cat:'CODE'},{name:'Keybase Email',cat:'SOCIAL'},
    {name:'OpenPGP',cat:'SECURITY'},{name:'XposedOrNot',cat:'SECURITY'},
    {name:'MX Check',cat:'EMAIL'},{name:'MailCheck.ai',cat:'EMAIL'}
  ];
  var totalExpected=emailTiles.length+verified.length;
  var found=0,scanned=0;
  var tileNameMap={'Gravatar':'Gravatar','GitHub':'GitHub Email','Keybase':'Keybase Email',
    'OpenPGP (keys.openpgp.org)':'OpenPGP','XposedOrNot (breach data)':'XposedOrNot',
    'HaveIBeenPwned (breach data)':'XposedOrNot'};

  _tileIdx=0;
  emailTiles.forEach(function(t){makeTile(t.name);setTile(t.name,'checking');});
  verified.forEach(function(p){makeTile(p.name);setTile(p.name,'checking');});
  linkOnly.forEach(function(p){var lnk=p.link?p.link(null,user):null;if(lnk)addLinkPill(p.name,p.cat,lnk);});

  await Promise.allSettled([
    /* 1 — email-specific checks (Gravatar, GitHub, Keybase, OpenPGP, XposedOrNot, EVA, MailCheck) */
    (async function(){
      try{
        var ctrl=new AbortController();var to=setTimeout(function(){ctrl.abort();},20000);
        var res=await fetch('/api/email',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({email:email}),signal:ctrl.signal});clearTimeout(to);
        if(!res.ok)throw new Error('Email API '+res.status);
        var d=await res.json();
        (d.confirmed||[]).sort(function(a,b){return (a.is_breach?1:0)-(b.is_breach?1:0);}).forEach(function(r){
          scanned++;
          var tileName=tileNameMap[r.name]||r.name;
          if(r.is_breach){
            // breach data: show as info (not an account), don't count as found
            setTile(tileName,'unverified');
            addCard({platform:r.name,url:r.url,category:r.cat,found:false,unverified:true,_extra:r.note||''});
            log('⚠ '+r.name+': breach data','');
          }else{
            found++;setTile(tileName,'found');addBlip();
            addCard({platform:r.name,url:r.url,category:r.cat,found:true,_extra:r.note||''});
            log('✓ '+r.name+': found','ok');
          }
          updateCounts(found,scanned,totalExpected);
        });
        var confirmedTiles=new Set((d.confirmed||[]).map(function(r){return tileNameMap[r.name]||r.name;}));
        ['Gravatar','GitHub Email','Keybase Email','OpenPGP','XposedOrNot'].forEach(function(n){
          if(!confirmedTiles.has(n)){scanned++;setTile(n,'notfound');updateCounts(found,scanned,totalExpected);}
        });
        var mxv=(d.validation||{}).mx;
        if(mxv){
          scanned++;
          if(mxv.null_mx===true){
            setTile('MX Check','notfound');
            addCard({platform:'MX / Domain Check',found:false,info:true,url:null,category:'EMAIL',
              _extra:'Domain: '+esc(mxv.domain)+' · Does not accept email (null MX) · Disposable: '+(mxv.is_disposable?'⚠ Yes':'✓ No')});
          }else{
            var mxOk=(mxv.has_mx===true)||(mxv.has_mx===null);
            setTile('MX Check',mxOk?'unverified':'notfound');
            if(mxOk){
              var mxExtra='Domain: '+esc(mxv.domain)+' · MX: '+(mxv.has_mx===true?'✓ Found':mxv.has_mx===null?'Unknown':'✗ None')+' · Disposable: '+(mxv.is_disposable?'⚠ Yes':'✓ No');
              addCard({platform:'MX / Domain Check',found:false,info:true,url:null,category:'EMAIL',_extra:mxExtra});
            }
          }
        }else{scanned++;setTile('MX Check','notfound');}
        updateCounts(found,scanned,totalExpected);
        var mc=(d.validation||{}).mailcheck;
        if(mc){
          scanned++;setTile('MailCheck.ai','unverified');
          addCard({platform:'MailCheck.ai',found:false,info:true,url:null,category:'EMAIL',
            _extra:'Disposable: '+(mc.disposable?'⚠ Yes':'✓ No')+' · MX Valid: '+(mc.mx?'✓ Yes':'✗ No')+' · Alias: '+(mc.alias?'Yes':'No')});
        }else{scanned++;setTile('MailCheck.ai','notfound');}
        updateCounts(found,scanned,totalExpected);
      }catch(e2){
        log('Email API error: '+e2.message,'err');
        emailTiles.forEach(function(t){scanned++;setTile(t.name,'unverified');updateCounts(found,scanned,totalExpected);});
      }
    })(),
    /* 2 — username-part platform check (shown as "same username, not confirmed") */
    (async function(){
      var alsoChk=document.getElementById('inp-also-username');
      if(alsoChk&&!alsoChk.checked){return;}
      try{
        var ctrl2=new AbortController();var to2=setTimeout(function(){ctrl2.abort();},55000);
        var res2=await fetch('/api/username',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({username:user}),signal:ctrl2.signal});clearTimeout(to2);
        if(!res2.ok)throw new Error('Username API '+res2.status);
        var d2=await res2.json();
        (d2.results||[]).forEach(function(r){
          scanned++;
          if(r.status==='found'){
            // Same username found elsewhere — do NOT count as found (email not confirmed)
            setTile(r.name,'unverified');
            addCard({platform:r.name,url:r.url,category:r.cat,found:false,unverified:true,
              _extra:'Username "'+esc(user)+'" exists — same as email prefix but not confirmed as same person'});
            log('? '+r.name+': same username as email prefix (not counted as found)','');
          }else if(r.status==='unverified'){
            setTile(r.name,'unverified');
          }else{
            setTile(r.name,'notfound');
          }
          updateCounts(found,scanned,totalExpected);
        });
      }catch(e3){
        log('Username API error: '+e3.message,'err');
        verified.forEach(function(p){scanned++;setTile(p.name,'unverified');updateCounts(found,scanned,totalExpected);});
      }
    })()
  ]);

  /* Email OSINT investigation card */
  var infoCard=document.createElement('div');infoCard.className='result-card';infoCard.style.opacity='0';
  var mkLink=function(label,href){return '<a class="open-btn" href="'+href+'" target="_blank" rel="noopener noreferrer">'+label+' ↗</a>';};
  infoCard.innerHTML=
    '<div class="result-card-top"><div class="result-fav"><span style="font:600 15px var(--font-body)">✉</span></div>'+
    '<span class="result-platform">Email OSINT</span><span class="result-cat">'+esc(domain)+'</span>'+
    '<span class="result-status status-found">✓ Analysed</span></div>'+
    '<div style="margin:12px 0 4px">'+
      '<div class="email-osint-section"><div class="email-osint-label">🔓 Breach &amp; Reputation</div><div class="email-osint-links">'+
        mkLink('Have I Been Pwned','https://haveibeenpwned.com/account/'+emailEnc)+
        mkLink('Dehashed','https://dehashed.com/search?query='+emailEnc)+
        mkLink('Intelligence X','https://intelx.io/?s='+emailEnc)+
        mkLink('LeakCheck','https://leakcheck.io/email/'+emailEnc)+
        mkLink('BreachDirectory','https://breachdirectory.org/check?input='+emailEnc)+
        mkLink('Snusbase','https://snusbase.com/')+
      '</div></div>'+
      '<div class="email-osint-section"><div class="email-osint-label">✉ Email Verification</div><div class="email-osint-links">'+
        mkLink('Hunter.io','https://hunter.io/email-verifier/'+emailEnc)+
        mkLink('EVA API','https://api.eva.pingutil.com/email?email='+emailEnc)+
        mkLink('MXToolbox','https://mxtoolbox.com/SuperTool.aspx?action=mx%3a'+encodeURIComponent(domain)+'&run=toolpage')+
        mkLink('MailTester','https://www.mail-tester.com/')+
      '</div></div>'+
      '<div class="email-osint-section"><div class="email-osint-label">🔍 Search Engines</div><div class="email-osint-links">'+
        mkLink('Google','https://www.google.com/search?q='+qEnc)+
        mkLink('Bing','https://www.bing.com/search?q='+qEnc)+
        mkLink('DuckDuckGo','https://duckduckgo.com/?q='+qEnc)+
        mkLink('Yandex','https://yandex.com/search/?text='+qEnc)+
        mkLink('StartPage','https://www.startpage.com/search?q='+qEnc)+
      '</div></div>'+
      '<div class="email-osint-section"><div class="email-osint-label">👤 People Search</div><div class="email-osint-links">'+
        mkLink('Spokeo','https://www.spokeo.com/email-search/'+emailEnc)+
        mkLink('BeenVerified','https://www.beenverified.com/email/'+emailEnc+'/')+
        mkLink('TruthFinder','https://www.truthfinder.com/email-search/'+emailEnc+'/')+
        mkLink('Pipl','https://pipl.com/search/?q='+emailEnc+'&l=&sloc=&in=1')+
        mkLink('epieos','https://epieos.com/?q='+emailEnc+'&t=email')+
        mkLink('WhitePages','https://www.whitepages.com/email/'+emailEnc)+
        mkLink('Intelius','https://www.intelius.com/email-lookup/'+emailEnc+'/')+
      '</div></div>'+
      '<div class="email-osint-section"><div class="email-osint-label">🛠 OSINT Tools</div><div class="email-osint-links">'+
        mkLink('Epieos (Google Acct)','https://epieos.com/?q='+emailEnc+'&t=email')+
        mkLink('Holehe (run locally)','https://github.com/megadose/holehe')+
        mkLink('GHunt (Google)','https://github.com/mxrch/GHunt')+
        mkLink('h8mail','https://github.com/khast3x/h8mail')+
        mkLink('EmailHarvester','https://github.com/maldevel/EmailHarvester')+
      '</div></div>'+
    '</div>'+
    '<div class="result-meta"><span>Username: '+esc(user)+'</span><span>Domain: '+esc(domain)+'</span></div>';
  document.getElementById('results-content').prepend(infoCard);
  if(typeof anime!=='undefined')anime({targets:infoCard,opacity:[0,1],translateY:[-10,0],scale:[0.97,1],duration:480,easing:'spring(1,80,12,0)'});
  else infoCard.style.opacity='1';

  stopRadar();stopTimer();
  document.getElementById('scan-status-text').textContent='Done. '+found+' results for '+email+' ('+linkOnly.length+' quick links added)';
  log('Email scan complete. '+found+' found.','ok');
  finishDisplay();
}

/* ── MD5 for Gravatar (inline implementation) ──── */
function emailMd5(str){
  function hc(n){var s='';for(var j=0;j<=3;j++)s+='0123456789abcdef'.charAt((n>>(j*8+4))&0xF)+'0123456789abcdef'.charAt((n>>(j*8))&0xF);return s;}
  function ad(x,y){var l=(x&0xFFFF)+(y&0xFFFF),m=(x>>16)+(y>>16)+(l>>16);return(m<<16)|(l&0xFFFF);}
  function rl(n,c){return(n<<c)|(n>>>(32-c));}
  function cm(q,a,b,x,s,t){return ad(rl(ad(ad(a,q),ad(x,t)),s),b);}
  function ff(a,b,c,d,x,s,t){return cm((b&c)|((~b)&d),a,b,x,s,t);}
  function gg(a,b,c,d,x,s,t){return cm((b&d)|(c&(~d)),a,b,x,s,t);}
  function hh(a,b,c,d,x,s,t){return cm(b^c^d,a,b,x,s,t);}
  function ii(a,b,c,d,x,s,t){return cm(c^(b|(~d)),a,b,x,s,t);}
  var s=unescape(encodeURIComponent(str));
  var nb=((s.length+8)>>6)+1,bl=new Array(nb*16);
  for(var i=0;i<nb*16;i++)bl[i]=0;
  for(i=0;i<s.length;i++)bl[i>>2]|=s.charCodeAt(i)<<((i%4)*8);
  bl[i>>2]|=0x80<<((i%4)*8);bl[nb*16-2]=s.length*8;
  var a=1732584193,b=-271733879,c=-1732584194,d=271733878,oa,ob,oc,od;
  for(i=0;i<bl.length;i+=16){
    oa=a;ob=b;oc=c;od=d;
    a=ff(a,b,c,d,bl[i],7,-680876936);d=ff(d,a,b,c,bl[i+1],12,-389564586);c=ff(c,d,a,b,bl[i+2],17,606105819);b=ff(b,c,d,a,bl[i+3],22,-1044525330);
    a=ff(a,b,c,d,bl[i+4],7,-176418897);d=ff(d,a,b,c,bl[i+5],12,1200080426);c=ff(c,d,a,b,bl[i+6],17,-1473231341);b=ff(b,c,d,a,bl[i+7],22,-45705983);
    a=ff(a,b,c,d,bl[i+8],7,1770035416);d=ff(d,a,b,c,bl[i+9],12,-1958414417);c=ff(c,d,a,b,bl[i+10],17,-42063);b=ff(b,c,d,a,bl[i+11],22,-1990404162);
    a=ff(a,b,c,d,bl[i+12],7,1804603682);d=ff(d,a,b,c,bl[i+13],12,-40341101);c=ff(c,d,a,b,bl[i+14],17,-1502002290);b=ff(b,c,d,a,bl[i+15],22,1236535329);
    a=gg(a,b,c,d,bl[i+1],5,-165796510);d=gg(d,a,b,c,bl[i+6],9,-1069501632);c=gg(c,d,a,b,bl[i+11],14,643717713);b=gg(b,c,d,a,bl[i],20,-373897302);
    a=gg(a,b,c,d,bl[i+5],5,-701558691);d=gg(d,a,b,c,bl[i+10],9,38016083);c=gg(c,d,a,b,bl[i+15],14,-660478335);b=gg(b,c,d,a,bl[i+4],20,-405537848);
    a=gg(a,b,c,d,bl[i+9],5,568446438);d=gg(d,a,b,c,bl[i+14],9,-1019803690);c=gg(c,d,a,b,bl[i+3],14,-187363961);b=gg(b,c,d,a,bl[i+8],20,1163531501);
    a=gg(a,b,c,d,bl[i+13],5,-1444681467);d=gg(d,a,b,c,bl[i+2],9,-51403784);c=gg(c,d,a,b,bl[i+7],14,1735328473);b=gg(b,c,d,a,bl[i+12],20,-1926607734);
    a=hh(a,b,c,d,bl[i+5],4,-378558);d=hh(d,a,b,c,bl[i+8],11,-2022574463);c=hh(c,d,a,b,bl[i+11],16,1839030562);b=hh(b,c,d,a,bl[i+14],23,-35309556);
    a=hh(a,b,c,d,bl[i+1],4,-1530992060);d=hh(d,a,b,c,bl[i+4],11,1272893353);c=hh(c,d,a,b,bl[i+7],16,-155497632);b=hh(b,c,d,a,bl[i+10],23,-1094730640);
    a=hh(a,b,c,d,bl[i+13],4,681279174);d=hh(d,a,b,c,bl[i],11,-358537222);c=hh(c,d,a,b,bl[i+3],16,-722521979);b=hh(b,c,d,a,bl[i+6],23,76029189);
    a=hh(a,b,c,d,bl[i+9],4,-640364487);d=hh(d,a,b,c,bl[i+12],11,-421815835);c=hh(c,d,a,b,bl[i+15],16,530742520);b=hh(b,c,d,a,bl[i+2],23,-995338651);
    a=ii(a,b,c,d,bl[i],6,-198630844);d=ii(d,a,b,c,bl[i+7],10,1126891415);c=ii(c,d,a,b,bl[i+14],15,-1416354905);b=ii(b,c,d,a,bl[i+5],21,-57434055);
    a=ii(a,b,c,d,bl[i+12],6,1700485571);d=ii(d,a,b,c,bl[i+3],10,-1894986606);c=ii(c,d,a,b,bl[i+10],15,-1051523);b=ii(b,c,d,a,bl[i+1],21,-2054922799);
    a=ii(a,b,c,d,bl[i+8],6,1873313359);d=ii(d,a,b,c,bl[i+15],10,-30611744);c=ii(c,d,a,b,bl[i+6],15,-1560198380);b=ii(b,c,d,a,bl[i+13],21,1309151649);
    a=ii(a,b,c,d,bl[i+4],6,-145523070);d=ii(d,a,b,c,bl[i+11],10,-1120210379);c=ii(c,d,a,b,bl[i+2],15,718787259);b=ii(b,c,d,a,bl[i+9],21,-343485551);
    a=ad(a,oa);b=ad(b,ob);c=ad(c,oc);d=ad(d,od);
  }
  return hc(a)+hc(b)+hc(c)+hc(d);
}

/* ── BROWSER DOMAIN SCAN ───────────────────────── */
async function browserScanDomain(rawDomain){
  var domain=rawDomain.replace(/^https?:\/\//i,'').split(/[\/\?#:]/)[0].toLowerCase().trim();
  var parts=domain.split('.');
  var baseName=parts.length>=2?parts[parts.length-2]:parts[0];
  var currentTld=parts.length>=2?'.'+parts[parts.length-1]:'';

  log('Domain scan: '+domain,'ok');
  document.getElementById('scan-status-text').textContent='Investigating '+domain+'...';
  document.getElementById('platform-grid').hidden=true;
  var wrap=document.getElementById('results-content');
  wrap.innerHTML='';
  updateCounts(0,0,5);

  /* ─ All 5 checks run server-side via /api/domain ─ */
  var dnsRec={};
  var rdap=null;
  var ip=null;
  var ipInfo=null;
  var reachable=false;
  var tldResults={};
  var dnsError=false;
  updateCounts(0,1,5);
  try{
    var ctrl=new AbortController();var to=setTimeout(function(){ctrl.abort();},35000);
    var apiRes=await fetch('/api/domain',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({domain:domain}),signal:ctrl.signal});
    clearTimeout(to);
    if(!apiRes.ok){
      var errData=await apiRes.json().catch(function(){return{};});
      if(errData.error==='blocked'){
        wrap.innerHTML='<div class="result-card" style="text-align:center;padding:32px 24px"><div style="color:var(--risk);font:600 14px var(--font-body)">⚠ Refused — private or reserved address</div></div>';
        document.getElementById('scan-status-text').textContent='Scan refused — private address';
        stopRadar();stopTimer();finishDisplay();return;
      }
      throw new Error('Domain API '+apiRes.status);
    }
    var apiData=await apiRes.json();
    if(apiData.error==='blocked'){
      wrap.innerHTML='<div class="result-card" style="text-align:center;padding:32px 24px"><div style="color:var(--risk);font:600 14px var(--font-body)">⚠ Refused — private or reserved address</div></div>';
      document.getElementById('scan-status-text').textContent='Scan refused — private address';
      stopRadar();stopTimer();finishDisplay();return;
    }
    dnsRec=apiData.dns||{};
    rdap=apiData.rdap||null;
    ip=apiData.ip||null;
    ipInfo=apiData.ip_info||null;
    reachable=apiData.reachable===true;
    tldResults=apiData.tlds||{};
    dnsError=apiData.dns_error===true;
    updateCounts(4,5,5);
    log('DNS: '+Object.keys(dnsRec).length+' types  RDAP: '+(rdap?'yes':'no'),'ok');
  }catch(e){
    log('Domain API error: '+e.message,'err');
    wrap.innerHTML='<div class="result-card" style="text-align:center;padding:32px 24px"><div style="color:var(--maybe);font:600 14px var(--font-body)">⚠ Domain scan failed — try again later</div>'+
      '<button id="retry-btn-d" style="margin-top:12px;padding:8px 20px;background:transparent;border:1px solid var(--maybe);color:var(--maybe);border-radius:8px;font:600 12px var(--font-body);cursor:pointer">↺ Retry</button></div>';
    var _retryD=document.getElementById('retry-btn-d');
    if(_retryD){_retryD.addEventListener('click',function(){document.getElementById('btn-domain').click();});}
    document.getElementById('scan-status-text').textContent='Scan failed — '+domain;
    stopRadar();stopTimer();finishDisplay();return;
  }

  /* ─ Parse RDAP ─ */
  var reg=parseRdap(rdap);

  /* ─ Build result card ─ */
  var card=document.createElement('div');card.className='result-card domain-whois-card';card.style.opacity='0';

  /* Header */
  var header='<div class="result-card-top" style="margin-bottom:16px">'+
    '<div class="result-fav result-fav-letter" style="background:hsl('+(domain.charCodeAt(0)*47+(domain.charCodeAt(1)||0)*31)%360+',55%,38%)">'+(domain[0]||'?').toUpperCase()+'</div>'+
    '<span class="result-platform" style="font-size:17px">'+esc(domain)+'</span>'+
    (ip?'<span style="font:400 11px var(--font-data);color:rgba(255,255,255,.5)">'+esc(ip)+'</span>':'')+
    '<span class="result-status '+(reachable?'status-found':dnsError?'status-unverified':'status-notfound')+'">'+(reachable?'✓ Online':dnsError?'? Could not check':'⬛ Offline')+'</span>'+
    '</div>'+
    '<div class="result-link-row" style="margin-bottom:16px">'+
    '<div class="result-url-text"><a href="https://'+esc(domain)+'" target="_blank" rel="noopener noreferrer">https://'+esc(domain)+'</a></div>'+
    '<a class="open-btn" href="https://'+esc(domain)+'" target="_blank" rel="noopener noreferrer">Visit ↗</a>'+
    '</div>';

  /* Summary boxes */
  var summaryBoxes='<div class="whois-grid" style="display:grid;grid-template-columns:repeat(auto-fill,minmax(160px,1fr));gap:8px;margin-bottom:18px">';
  function infoBox(label,value,dim){return'<div style="background:rgba(0,0,0,.35);border:1px solid rgba(255,255,255,.07);border-radius:10px;padding:11px 13px"><div style="font:600 9px var(--font-body);letter-spacing:.12em;text-transform:uppercase;color:rgba(255,255,255,.35);margin-bottom:5px">'+esc(label)+'</div><div style="font:600 12px var(--font-data);color:'+(dim?'rgba(255,255,255,.7)':'var(--white)')+';word-break:break-word">'+value+'</div></div>';}
  if(reg){
    if(reg.created)summaryBoxes+=infoBox('Registered',esc(reg.created));
    if(reg.updated)summaryBoxes+=infoBox('Updated',esc(reg.updated));
    if(reg.expires)summaryBoxes+=infoBox('Expires',esc(reg.expires));
    if(reg.registrar)summaryBoxes+=infoBox('Registrar',esc(reg.registrar));
    if(reg.registrarWhois)summaryBoxes+=infoBox('WHOIS Server',esc(reg.registrarWhois),true);
  }
  if(ip)summaryBoxes+=infoBox('IP Address',esc(ip));
  if(ipInfo){
    if(ipInfo.country_name)summaryBoxes+=infoBox('Country',esc(ipInfo.country_name)+(ipInfo.country_code?' ('+esc(ipInfo.country_code)+')':''));
    if(ipInfo.org)summaryBoxes+=infoBox('ISP / ASN',esc(ipInfo.org),true);
    if(ipInfo.city&&ipInfo.region)summaryBoxes+=infoBox('Location',esc(ipInfo.city)+', '+esc(ipInfo.region),true);
  }
  summaryBoxes+='</div>';

  /* Domain Status */
  var statusHtml='';
  if(reg&&reg.status&&reg.status.length){
    statusHtml='<div class="whois-section"><div class="whois-section-title">Domain Status</div><div style="display:flex;flex-wrap:wrap;gap:5px">'+
      reg.status.map(function(s){
        var short=s.replace(/https?:\/\/.*/,'').trim();
        var col=short.includes('ok')||short.includes('active')?'var(--lime)':short.includes('Prohibit')||short.includes('lock')?'var(--maybe)':'rgba(255,255,255,.5)';
        return'<span style="font:600 9px var(--font-data);letter-spacing:.08em;padding:3px 8px;border-radius:999px;border:1px solid '+col+';color:'+col+'">'+esc(short)+'</span>';
      }).join('')+'</div></div>';
  }

  /* Nameservers */
  var nsHtml='';
  var nsArr=[];
  if(reg&&reg.nameservers&&reg.nameservers.length)nsArr=reg.nameservers;
  else if(dnsRec.NS&&dnsRec.NS.length)nsArr=dnsRec.NS;
  if(nsArr.length){
    nsHtml='<div class="whois-section"><div class="whois-section-title">Nameservers</div>'+
      nsArr.map(function(ns){return'<div style="font:400 12px var(--font-data);color:rgba(255,255,255,.75);padding:4px 0;border-bottom:1px solid rgba(255,255,255,.05)">'+esc(ns.replace(/\.$/,''))+'</div>';}).join('')+'</div>';
  }

  /* DNS Records */
  var dnsHtml='<div class="whois-section"><div class="whois-section-title">DNS Records</div>';
  var dnsOrder=['A','AAAA','MX','TXT','SOA','CNAME'];
  dnsOrder.forEach(function(t){
    if(!dnsRec[t]||!dnsRec[t].length)return;
    var isNullMx=t==='MX'&&dnsRec[t].length===1&&/^\s*\d*\s*\.\s*$/.test(dnsRec[t][0]);
    dnsHtml+='<div style="margin-bottom:10px"><div style="font:700 9px var(--font-body);letter-spacing:.1em;text-transform:uppercase;color:var(--lime);margin-bottom:3px">'+esc(t)+'</div>'+
      (isNullMx
        ?'<div style="font:400 11px var(--font-data);color:rgba(255,255,255,.45);font-style:italic;padding:3px 0">Does not accept email (null MX)</div>'
        :dnsRec[t].map(function(v){return'<div style="font:400 11px var(--font-data);color:rgba(255,255,255,.7);word-break:break-all;padding:3px 0;border-bottom:1px solid rgba(255,255,255,.04)">'+esc(v)+'</div>';}).join('')
      )+'</div>';
  });
  dnsHtml+='</div>';

  /* TLD checks */
  var tldHtml='<div class="whois-section"><div class="whois-section-title">Same Name in Other Extensions</div><div style="display:flex;flex-wrap:wrap;gap:6px">';
  Object.keys(tldResults).sort().forEach(function(tldName){
    var status=tldResults[tldName];
    var col=status==='registered'?'rgba(255,255,255,.75)':status==='no_dns'?'rgba(255,255,255,.25)':'rgba(255,255,255,.18)';
    var label=status==='registered'?'Registered':status==='no_dns'?'No DNS record':'Could not check';
    tldHtml+='<span style="font:600 10px var(--font-data);padding:4px 10px;border-radius:6px;border:1px solid '+col+';color:'+col+'">'+esc(tldName)+' '+label+'</span>';
  });
  tldHtml+='</div></div>';

  /* Investigation links (compact, no big section header) */
  var linksHtml='<div style="display:flex;flex-wrap:wrap;gap:6px;margin-top:14px;padding-top:12px;border-top:1px solid rgba(255,255,255,.07)">'+
    '<a class="open-btn" href="https://who.is/whois/'+encodeURIComponent(domain)+'" target="_blank" rel="noopener noreferrer">who.is ↗</a>'+
    '<a class="open-btn" href="https://www.shodan.io/search?query=hostname%3A'+encodeURIComponent(domain)+'" target="_blank" rel="noopener noreferrer">Shodan ↗</a>'+
    '<a class="open-btn" href="https://crt.sh/?q='+'%25.'+encodeURIComponent(domain)+'" target="_blank" rel="noopener noreferrer">crt.sh ↗</a>'+
    '<a class="open-btn" href="https://web.archive.org/web/*/'+encodeURIComponent('https://'+domain)+'*" target="_blank" rel="noopener noreferrer">Wayback ↗</a>'+
    '<a class="open-btn" href="https://www.virustotal.com/gui/domain/'+encodeURIComponent(domain)+'" target="_blank" rel="noopener noreferrer">VirusTotal ↗</a>'+
    '<a class="open-btn" href="https://search.censys.io/hosts?q='+encodeURIComponent(domain)+'" target="_blank" rel="noopener noreferrer">Censys ↗</a>'+
    '</div>';

  card.innerHTML=header+summaryBoxes+statusHtml+nsHtml+dnsHtml+tldHtml+linksHtml;
  wrap.appendChild(card);
  if(typeof anime!=='undefined')anime({targets:card,opacity:[0,1],translateY:[-10,0],scale:[0.97,1],duration:500,easing:'spring(1,80,12,0)'});
  else card.style.opacity='1';

  stopRadar();stopTimer();
  document.getElementById('scan-status-text').textContent='Domain analysis complete — '+domain;
  log('Done. RDAP:'+(reg?'yes':'no')+' DNS:'+Object.keys(dnsRec).length+' types IP:'+ip,'ok');
  finishDisplay();
}

function parseRdap(d){
  if(!d)return null;
  var info={status:[],nameservers:[],registrar:null,registrarWhois:null,created:null,updated:null,expires:null};
  if(d.status)info.status=d.status;
  if(d.nameservers)info.nameservers=d.nameservers.map(function(ns){return(ns.ldhName||ns.unicodeName||'').toLowerCase();});
  if(d.events)d.events.forEach(function(e){
    var d2=e.eventDate?new Date(e.eventDate):null;
    var fmt=d2?d2.toLocaleDateString('en-US',{year:'numeric',month:'long',day:'numeric'}):null;
    if(e.eventAction==='registration')info.created=fmt;
    if(e.eventAction==='expiration')info.expires=fmt;
    if(e.eventAction==='last changed')info.updated=fmt;
  });
  if(d.entities)d.entities.forEach(function(ent){
    if(!ent.roles)return;
    if(ent.roles.includes('registrar')){
      if(ent.vcardArray&&ent.vcardArray[1])ent.vcardArray[1].forEach(function(v){if(v[0]==='fn')info.registrar=v[3];});
      if(ent.links)ent.links.forEach(function(l){if(l.rel==='related'&&l.href&&l.href.includes('whois'))info.registrarWhois=l.href;});
    }
  });
  return info;
}

function flag(iso){
  if(!iso||iso.length!==2)return '';
  var c=iso.toUpperCase();
  return String.fromCodePoint(...[...c].map(ch=>ch.charCodeAt(0)-65+0x1F1E6));
}
async function browserScanPhone(fullNumber){
  var n=fullNumber.replace(/\s+/g,'').replace(/^00/,'+');
  if(!n.startsWith('+'))n='+'+n;
  var e164=n;
  log('Phone lookup: '+e164,'ok');
  document.getElementById('scan-status-text').textContent='Analysing '+e164+'...';
  document.getElementById('results-content').innerHTML='';
  updateCounts(0,0,1);

  try{
    var ctrl=new AbortController();var to=setTimeout(function(){ctrl.abort();},15000);
    var res=await fetch('/api/phone',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({phone:e164}),signal:ctrl.signal});clearTimeout(to);
    if(!res.ok)throw new Error('Phone API '+res.status);
    var d=await res.json();

    if(d.error){log('Phone: '+d.error,'err');finishDisplay();return;}

    var isValid=d.valid||false;
    var intlFmt=d.intl||e164;
    var natFmt=d.national||e164;
    var lineType=d.line_type||null;
    var carrier=d.carrier_name||null;
    var country=d.country||d.iso||'';
    var iso=d.iso||'';
    var dial=d.dial||'';
    var validityText=d.format_text||'Unknown';
    var validityColor=isValid?'var(--lime)':'var(--risk)';

    function row(label,value,accent){
      return'<div style="display:flex;align-items:baseline;gap:14px;padding:9px 0;border-bottom:1px solid rgba(255,255,255,.06)">'+
        '<div style="font:600 9px var(--font-body);letter-spacing:.1em;text-transform:uppercase;color:rgba(255,255,255,.35);min-width:130px;flex-shrink:0">'+esc(label)+'</div>'+
        '<div style="font:'+(accent?'700':'500')+' 13px var(--font-data);color:'+(accent?'var(--lime)':'rgba(255,255,255,.88)')+';word-break:break-all">'+value+'</div>'+
        '</div>';
    }

    var html=
      '<div class="result-card-top" style="margin-bottom:16px">'+
        '<div class="result-fav" style="font-size:20px">'+esc(flag(iso)||'☎')+'</div>'+
        '<span class="result-platform" style="font-size:17px">'+esc(intlFmt)+'</span>'+
        '<span class="result-status '+(isValid?'status-found':'status-notfound')+'">'+(isValid?'✓ Valid':'✗ Invalid')+'</span>'+
      '</div>'+
      '<div style="margin-bottom:16px">'+
        row('Number',esc(e164),true)+
        '<div style="display:flex;align-items:baseline;gap:14px;padding:9px 0;border-bottom:1px solid rgba(255,255,255,.06)">'+
          '<div style="font:600 9px var(--font-body);letter-spacing:.1em;text-transform:uppercase;color:rgba(255,255,255,.35);min-width:130px;flex-shrink:0">Validity</div>'+
          '<div style="font:600 13px var(--font-data);color:'+validityColor+'">'+esc(validityText)+'</div>'+
        '</div>'+
        (lineType?row('Line type',esc(lineType)):'<div style="display:flex;align-items:baseline;gap:14px;padding:9px 0;border-bottom:1px solid rgba(255,255,255,.06)"><div style="font:600 9px var(--font-body);letter-spacing:.1em;text-transform:uppercase;color:rgba(255,255,255,.35);min-width:130px;flex-shrink:0">Line type</div><div style="font:400 12px var(--font-data);color:rgba(255,255,255,.35);font-style:italic">Undetermined for this prefix</div></div>')+
        (carrier?row('Carrier',esc(carrier)):'<div style="display:flex;align-items:baseline;gap:14px;padding:9px 0;border-bottom:1px solid rgba(255,255,255,.06)"><div style="font:600 9px var(--font-body);letter-spacing:.1em;text-transform:uppercase;color:rgba(255,255,255,.35);min-width:130px;flex-shrink:0">Carrier</div><div style="font:400 12px var(--font-data);color:rgba(255,255,255,.35);font-style:italic">Use Truecaller / WhitePages for carrier info</div></div>')+
        row('International format',esc(intlFmt))+
        row('National format',esc(natFmt))+
        (country?row('Country',esc(country+(dial?' ('+dial+')':''))):'');

    if(d.geocode_location&&d.geocode_location.trim().toLowerCase()!==(country||'').trim().toLowerCase()){
      html+=row('Area / Region',esc(d.geocode_location));
    }
    if(d.india_mobile){
      html+='<div style="display:flex;align-items:baseline;gap:14px;padding:9px 0;border-bottom:1px solid rgba(255,255,255,.06)">'+
        '<div style="font:600 9px var(--font-body);letter-spacing:.1em;text-transform:uppercase;color:rgba(255,255,255,.35);min-width:130px;flex-shrink:0">India Mobile</div>'+
        '<div style="font:600 13px var(--font-data);color:var(--lime)">✓ Valid India mobile prefix</div></div>';
    }
    html+=row('Registration','not verified');

    html+=
      '</div>'+
      '<div style="display:flex;flex-wrap:wrap;gap:6px;padding-top:12px;border-top:1px solid rgba(255,255,255,.07)">'+
        '<a class="open-btn" href="https://www.truecaller.com/search/'+esc(iso.toLowerCase())+'/'+esc(natFmt.replace(/\D/g,''))+'" target="_blank" rel="noopener noreferrer">Truecaller ↗</a>'+
        '<a class="open-btn" href="https://www.numlookup.com/?q='+esc(e164.replace('+',''))+'" target="_blank" rel="noopener noreferrer">NumLookup ↗</a>'+
        '<a class="open-btn" href="https://www.spokeo.com/phone/'+esc(e164.replace('+',''))+'" target="_blank" rel="noopener noreferrer">Spokeo ↗</a>'+
        '<a class="open-btn" href="https://www.whitepages.com/phone/'+esc(e164)+'" target="_blank" rel="noopener noreferrer">WhitePages ↗</a>'+
      '</div>';

    var wrap=document.getElementById('results-content');
    var card=document.createElement('div');card.className='result-card';card.style.opacity='0';
    card.innerHTML=html;
    wrap.appendChild(card);
    if(typeof anime!=='undefined')anime({targets:card,opacity:[0,1],translateY:[-10,0],scale:[0.97,1],duration:480,easing:'spring(1,80,12,0)'});
    else card.style.opacity='1';

    updateCounts(1,1,1);stopRadar();stopTimer();
    document.getElementById('scan-status-text').textContent='Phone analysis complete — '+intlFmt;
    log('Phone: valid='+isValid+' type='+lineType+(carrier?' carrier='+carrier:''),'ok');
  }catch(err){
    log('Phone scan error: '+err.message,'err');
    updateCounts(0,1,1);stopRadar();stopTimer();
  }
  finishDisplay();
}
function updateCounts(f,s,t){
  document.getElementById('cnt-found').textContent=f;
  document.getElementById('cnt-scanned').textContent=s;
  if(t>0)document.getElementById('progress-bar').style.width=Math.round(s/t*100)+'%';
}
var _tileIdx=0;
function makeTile(name){
  var g=document.getElementById('platform-grid');
  var el=document.createElement('div');el.className='plat-tile';el.style.opacity='0';el.style.transform='scale(0.9)';
  el.id='plat-'+name.replace(/\s+/g,'-').toLowerCase();
  el.innerHTML='<div class="plat-icon">'+esc(name[0])+'</div><span>'+esc(name)+'</span><div class="plat-status"></div>';
  g.appendChild(el);
  if(typeof anime!=='undefined')anime({targets:el,opacity:[0,1],scale:[0.9,1],duration:300,delay:_tileIdx*18,easing:'cubicBezier(0.22,1,0.36,1)'});
  else el.style.opacity='1';
  _tileIdx++;
}
function setTile(name,status){
  var el=document.getElementById('plat-'+name.replace(/\s+/g,'-').toLowerCase());
  if(!el)return;
  el.classList.remove('found','notfound','checking','unverified');
  el.classList.add(status);
}
function addCard(msg){
  var wrap=document.getElementById('results-content');
  // Only allow http/https URLs — strip anything else to prevent XSS via javascript: etc.
  if(msg.url&&!/^https?:\/\//i.test(msg.url))msg.url=null;
  var found=msg.found!==false;
  var card=document.createElement('div');card.className='result-card';
  if(msg.category)card.dataset.cat=msg.category;
  card.style.opacity='0';card.style.transform='translateY(-10px) scale(0.98)';
  var now=new Date().toLocaleString('en-GB',{day:'2-digit',month:'short',year:'numeric',hour:'2-digit',minute:'2-digit'});
  var platformName=msg.platform||msg.site||'Unknown';
  var initialLetter=esc((platformName)[0]);
  /* Letter icon uses platform name initial; hsl color from URL hostname for variety */
  var _hsl=(platformName.charCodeAt(0)*47+(platformName.charCodeAt(1)||0)*31)%360;
  if(msg.url){try{var _d=new URL(msg.url).hostname;_hsl=(_d.charCodeAt(0)*47+(_d.charCodeAt(1)||0)*31)%360;}catch{}}
  var favHtml='<div class="result-fav result-fav-letter" style="background:hsl('+_hsl+',55%,38%)">'+initialLetter+'</div>';
  var linkRow='';
  if(msg.url){
    linkRow='<div class="result-link-row">'+
      '<div class="result-url-text"><a href="'+esc(msg.url)+'" target="_blank" rel="noopener noreferrer">'+esc(msg.url)+'</a></div>'+
      '<a class="open-btn" href="'+esc(msg.url)+'" target="_blank" rel="noopener noreferrer">Visit ↗</a>'+
    '</div>';
  }
  var extraRow=msg._extra?'<div style="font:400 11px var(--font-body);color:var(--text-muted);margin:6px 0 2px;padding:6px 8px;background:rgba(255,255,255,.04);border-radius:6px">'+esc(msg._extra)+'</div>':'';
  var catBadge=msg.category?'<span class="result-cat">'+esc(msg.category)+'</span>':'';
  var timeBadge=msg.time?'<span>'+Number(msg.time).toFixed(2)+'s</span>':'';
  card.innerHTML=
    '<div class="result-card-top">'+
      favHtml+
      '<span class="result-platform">'+esc(platformName)+'</span>'+
      catBadge+
      '<span class="result-status '+(msg.info?'status-unverified':msg.unverified?'status-unverified':found?'status-found':'status-notfound')+'">'+(msg.info?'ℹ Info':msg.unverified?'? Unverified':found?'✓ Found':'✗ Not found')+'</span>'+
    '</div>'+
    extraRow+
    linkRow+
    '<div class="result-meta"><span>'+now+'</span>'+timeBadge+'</div>';
  wrap.appendChild(card);
  if(typeof anime!=='undefined'){
    anime({targets:card,opacity:[0,1],translateY:[-10,0],scale:[0.97,1],duration:480,easing:'spring(1,80,12,0)'});
  } else {
    card.style.opacity='1';card.style.transform='';
  }
}
function log(msg,cls){
  var term=document.getElementById('terminal');term.hidden=false;
  var line=document.createElement('span');line.className='terminal-line '+(cls||'');
  line.textContent='['+new Date().toLocaleTimeString()+'] '+msg;
  term.appendChild(line);term.scrollTop=term.scrollHeight;
}
function esc(s){return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;').replace(/'/g,'&#x27;');}

/* ── GITHUB STAR COUNT ─────────────────────────── */
function loadStarCount(){
  fetch('/api/stars').then(function(r){return r.ok?r.json():null;}).then(function(d){
    if(!d||typeof d.count!=='number')return;
    var el=document.getElementById('gh-star-count');
    if(el){el.textContent=d.count>=1000?(d.count/1000).toFixed(1)+'k':String(d.count);el.style.display='';}
  }).catch(function(){});
}

/* ── ENTRY POINT ───────────────────────────────── */
function bootstrap(){
  if(typeof anime!=='undefined'){runBoot();return;}
  var s=document.createElement('script');
  s.src='/lib/anime.min.js';
  s.onload=runBoot;
  s.onerror=function(){document.getElementById('boot').remove();initAll();};
  document.head.appendChild(s);
}
if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',bootstrap);
else bootstrap();

})();