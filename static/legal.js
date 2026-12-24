(function(){
  'use strict';

  /* 1. Split title into animated letters, preserving word spans */
  function animateTitle(){
    var h1=document.querySelector('.lg-title');
    if(!h1) return;
    h1.style.position='relative';
    var d=0;
    var words=Array.from(h1.querySelectorAll('.lg-word'));
    if(!words.length){
      // Fallback for plain-text h1
      var txt=h1.textContent.trim();
      h1.textContent='';
      for(var i=0;i<txt.length;i++){
        if(txt[i]===' '){h1.appendChild(document.createTextNode(' '));continue;}
        var s=document.createElement('span');
        s.className='lg-lt';s.setAttribute('aria-hidden','true');
        s.textContent=txt[i];s.style.animationDelay=d+'ms';
        h1.appendChild(s);d+=35;
      }
    }else{
      words.forEach(function(wordEl){
        var txt=wordEl.textContent;
        wordEl.textContent='';
        for(var i=0;i<txt.length;i++){
          var s=document.createElement('span');
          s.className='lg-lt';s.setAttribute('aria-hidden','true');
          s.textContent=txt[i];s.style.animationDelay=d+'ms';
          wordEl.appendChild(s);d+=35;
        }
      });
    }
    var w=document.createElement('span');
    w.className='lg-wipe';w.setAttribute('aria-hidden','true');
    h1.appendChild(w);
  }

  /* 2. Section numbers fill lime when section enters view */
  function initSectionView(){
    if(!window.IntersectionObserver) return;
    var obs=new IntersectionObserver(function(entries){
      entries.forEach(function(e){if(e.isIntersecting)e.target.classList.add('in-view');});
    },{threshold:0.1});
    document.querySelectorAll('.lg-section').forEach(function(s){obs.observe(s);});
  }

  /* 3. TOC active highlight + sliding lime bar */
  function initToc(){
    var links=Array.from(document.querySelectorAll('.lg-toc-a'));
    var ol=document.querySelector('.lg-toc ol');
    if(!links.length||!ol) return;

    var bar=document.createElement('div');
    bar.className='lg-toc-bar';
    ol.appendChild(bar);

    var items=links.map(function(a){
      var id=(a.getAttribute('href')||'').replace(/^#/,'');
      return{a:a,el:document.getElementById(id)};
    }).filter(function(x){return x.el;});

    function activate(){
      var sy=window.scrollY+Math.min(window.innerHeight*0.3,220);
      var pick=items[0];
      for(var i=0;i<items.length;i++){
        if(items[i].el.getBoundingClientRect().top+window.scrollY<=sy) pick=items[i];
      }
      links.forEach(function(a){a.classList.remove('on');});
      pick.a.classList.add('on');
      var li=pick.a.parentElement;
      var olR=ol.getBoundingClientRect(),liR=li.getBoundingClientRect();
      bar.style.top=(liR.top-olR.top+ol.scrollTop)+'px';
      bar.style.height=liR.height+'px';
    }

    window.addEventListener('scroll',activate,{passive:true});
    window.addEventListener('resize',activate,{passive:true});
    activate();
  }

  /* 4. Right art column — switch panel when section group enters view */
  function initArt(){
    var panels=Array.from(document.querySelectorAll('.lg-ap'));
    if(!panels.length) return;
    var map={};
    panels.forEach(function(p){
      (p.dataset.sections||'').split(' ').filter(Boolean).forEach(function(id){map[id]=p;});
    });
    var cur=panels[0];
    cur.classList.add('show');
    if(!window.IntersectionObserver) return;
    var obs=new IntersectionObserver(function(entries){
      entries.forEach(function(e){
        if(!e.isIntersecting) return;
        var p=map[e.target.id];
        if(p&&p!==cur){cur.classList.remove('show');p.classList.add('show');cur=p;}
      });
    },{threshold:0.3});
    Object.keys(map).forEach(function(id){
      var el=document.getElementById(id);
      if(el) obs.observe(el);
    });
  }

  /* 5. Smooth-scroll TOC anchor links */
  function initScroll(){
    document.querySelectorAll('.lg-toc-a').forEach(function(a){
      a.addEventListener('click',function(e){
        var id=(this.getAttribute('href')||'').replace(/^#/,'');
        var el=document.getElementById(id);
        if(!el) return;
        e.preventDefault();
        el.scrollIntoView({behavior:'smooth',block:'start'});
        history.pushState(null,'','#'+id);
      });
    });
  }

  document.addEventListener('DOMContentLoaded',function(){
    animateTitle();
    initSectionView();
    initToc();
    initArt();
    initScroll();
  });
})();
