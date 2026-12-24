(function(){
'use strict';
var STILL = typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion:reduce)').matches;
var board = new Array(9).fill(null); // null | 'X' | 'O'
var scoreAI = 0, scoreP = 0;
var gameOver = false;
var LINES = [[0,1,2],[3,4,5],[6,7,8],[0,3,6],[1,4,7],[2,5,8],[0,4,8],[2,4,6]];

// Build cells
var boardEl = document.getElementById('game-board');
var cells = [];
for(var i=0;i<9;i++){
  var cell = document.createElement('div');
  cell.className='cell';
  cell.setAttribute('role','gridcell');
  cell.setAttribute('tabindex','0');
  cell.setAttribute('aria-label', 'Cell '+(i+1)+', empty');
  cell.dataset.i = i;
  // Fingerprint SVG (player mark)
  cell.innerHTML =
    '<div class="print-wrap" aria-hidden="true">' +
    '<svg class="print-svg" viewBox="0 0 60 60">' +
    '<path class="print-arc a1" d="M30 44 C18 44 10 36 10 25 C10 14 18 8 30 8 C42 8 50 14 50 25 C50 36 42 44 30 44"/>' +
    '<path class="print-arc a2" d="M30 39 C21 39 16 32 16 25 C16 18 21 13 30 13 C39 13 44 18 44 25 C44 32 39 39 30 39"/>' +
    '<path class="print-arc a3" d="M30 34 C24 34 22 29 22 25 C22 21 24 18 30 18 C36 18 38 21 38 25 C38 29 36 34 30 34"/>' +
    '<path class="print-arc a4" d="M30 29 C27 29 27 26 27 25 C27 24 27 22 30 22 C33 22 33 24 33 25 C33 26 33 29 30 29"/>' +
    '<path class="print-arc a5" d="M30 48 C13 48 6 36 6 25 C6 10 15 4 30 4 C45 4 54 10 54 25 C54 36 47 48 30 48"/>' +
    '</svg></div>' +
    '<div class="eye-wrap" aria-hidden="true">' +
    '<svg class="eye-svg" viewBox="0 0 60 40">' +
    '<path class="eye-outline" d="M5,20 C15,5 45,5 55,20 C45,35 15,35 5,20 Z"/>' +
    '<circle class="eye-iris" cx="30" cy="20" r="10"/>' +
    '<circle class="eye-pupil" cx="30" cy="20" r="4.5"/>' +
    '</svg></div>';
  cells.push(cell);
  boardEl.appendChild(cell);
}

// Win line SVG overlay
var winSvg = document.createElementNS('http://www.w3.org/2000/svg','svg');
winSvg.id='win-line';winSvg.setAttribute('aria-hidden','true');
winSvg.setAttribute('viewBox','0 0 100 100');winSvg.setAttribute('preserveAspectRatio','none');
var winLine = document.createElementNS('http://www.w3.org/2000/svg','line');
winLine.classList.add('win-stroke');
winSvg.appendChild(winLine);
boardEl.style.position='relative';
boardEl.appendChild(winSvg);

function announce(msg){
  var el=document.getElementById('sr-status');
  el.textContent='';
  setTimeout(function(){el.textContent=msg;},50);
}

function getWinner(b){
  for(var l of LINES){
    if(b[l[0]]&&b[l[0]]===b[l[1]]&&b[l[0]]===b[l[2]])return{winner:b[l[0]],line:l};
  }
  return null;
}

function minimax(b, depth, maxing){
  var w = getWinner(b);
  if(w) return w.winner==='O' ? 10-depth : depth-10;
  if(b.every(function(c){return c!==null;})) return 0;
  var best = maxing ? -Infinity : Infinity;
  for(var i=0;i<9;i++){
    if(!b[i]){
      b[i]=maxing?'O':'X';
      var s=minimax(b,depth+1,!maxing);
      b[i]=null;
      best=maxing?Math.max(best,s):Math.min(best,s);
    }
  }
  return best;
}

function bestMove(b){
  var best=-Infinity, move=-1;
  for(var i=0;i<9;i++){
    if(!b[i]){
      b[i]='O';
      var s=minimax(b,0,false);
      b[i]=null;
      if(s>best){best=s;move=i;}
    }
  }
  return move;
}

function updateCell(idx, who){
  var cell=cells[idx];
  cell.classList.add('taken',who==='X'?'player':'ai');
  cell.setAttribute('aria-disabled','true');
  cell.setAttribute('tabindex','-1');
  cell.setAttribute('aria-label','Cell '+(idx+1)+', '+(who==='X'?'you':'eye'));
  board[idx]=who;
}

// Eye cursor tracking
var mouseX=0, mouseY=0;
document.addEventListener('mousemove',function(e){
  mouseX=e.clientX; mouseY=e.clientY;
  document.querySelectorAll('.cell.ai .eye-iris, .cell.ai .eye-pupil').forEach(function(el){
    var rect=el.closest('.cell').getBoundingClientRect();
    var cx=rect.left+rect.width/2;
    var cy=rect.top+rect.height/2;
    var dx=mouseX-cx, dy=mouseY-cy;
    var dist=Math.sqrt(dx*dx+dy*dy)||1;
    var r=el.classList.contains('eye-iris')?3.5:2;
    var ox=(dx/dist)*r, oy=(dy/dist)*r;
    el.setAttribute('cx',30+ox*0.7);
    el.setAttribute('cy',20+oy*0.5);
  });
});

function drawWinLine(line){
  var positions=[
    [16.7,16.7],[50,16.7],[83.3,16.7],
    [16.7,50],[50,50],[83.3,50],
    [16.7,83.3],[50,83.3],[83.3,83.3]
  ];
  var p1=positions[line[0]], p2=positions[line[2]];
  winLine.setAttribute('x1',p1[0]);winLine.setAttribute('y1',p1[1]);
  winLine.setAttribute('x2',p2[0]);winLine.setAttribute('y2',p2[1]);
  winLine.classList.add('show');
}

function showResult(type, msg){
  gameOver=true;
  cells.forEach(function(c){c.setAttribute('aria-disabled','true');c.style.cursor='default';});
  setTimeout(function(){
    var overlay=document.getElementById('result-overlay');
    var banner=document.getElementById('result-banner');
    banner.textContent=msg;
    banner.className=type==='win-ai'||type==='win-p'?'win':'draw';
    if(type==='win-ai'||type==='win-p'){
      var t1=document.getElementById('tape1');
      var t2=document.getElementById('tape2');
      var tapeTxt='TRACE FOUND ✦ SOURCE CHECKED ✦ TRACE FOUND ✦ SOURCE CHECKED ✦ TRACE FOUND ✦ SOURCE CHECKED ✦ TRACE FOUND ✦ SOURCE CHECKED ✦ ';
      t1.hidden=false;t2.hidden=false;
      t1.className='tape-wrap b tape-left';
      t2.className='tape-wrap b tape-right';
      var txt=tapeTxt;
      t1.innerHTML='<div class="tape-inner"><span>'+txt+'</span><span>'+txt+'</span></div>';
      t2.innerHTML='<div class="tape-inner"><span>'+txt+'</span><span>'+txt+'</span></div>';
    }
    overlay.removeAttribute('aria-hidden');
    overlay.classList.add('show');
    announce(msg);
  }, STILL?0:600);
}

function checkEnd(lastMove){
  var w=getWinner(board);
  if(w){
    drawWinLine(w.line);
    if(w.winner==='O'){scoreAI++;showResult('win-ai','FOUND YOU. THE EYE SEES EVERYTHING.');}
    else{scoreP++;showResult('win-p','YOU WIN. STAY HIDDEN.');}
    document.getElementById('score-ai').textContent=scoreAI;
    document.getElementById('score-p').textContent=scoreP;
    return true;
  }
  if(board.every(function(c){return c!==null;})){
    showResult('draw','NO TRACE. WELL HIDDEN.');
    return true;
  }
  return false;
}

var aiThinking=false;
function playerMove(idx){
  if(gameOver||board[idx]||aiThinking)return;
  updateCell(idx,'X');
  announce('Cell '+(idx+1)+' played.');
  if(checkEnd(idx))return;
  // AI turn
  aiThinking=true;
  cells.forEach(function(c){if(!c.classList.contains('taken'))c.setAttribute('aria-disabled','true');});
  setTimeout(function(){
    var m=bestMove(board.slice());
    if(m!==-1){
      updateCell(m,'O');
      announce('Eye plays cell '+(m+1)+'.');
    }
    aiThinking=false;
    cells.forEach(function(c){if(!c.classList.contains('taken')){c.removeAttribute('aria-disabled');c.setAttribute('tabindex','0');}});
    checkEnd(m);
  }, STILL?100:420);
}

// Click/touch
boardEl.addEventListener('click',function(e){
  var cell=e.target.closest('.cell');
  if(!cell)return;
  playerMove(parseInt(cell.dataset.i));
});

// Keyboard: Enter/Space on cell
boardEl.addEventListener('keydown',function(e){
  if(e.key==='Enter'||e.key===' '){
    var cell=e.target.closest('.cell');
    if(cell){e.preventDefault();playerMove(parseInt(cell.dataset.i));}
  }
});

// Numpad 1-9; Escape/Enter to restart after game over
document.addEventListener('keydown',function(e){
  if(gameOver&&(e.key==='Escape'||e.key==='Enter')){e.preventDefault();reset();return;}
  var n=parseInt(e.key);
  if(n>=1&&n<=9&&!isNaN(n)){playerMove(n-1);}
});

// Click anywhere on overlay to restart
document.getElementById('result-overlay').addEventListener('click',function(e){
  if(!e.target.closest('.btn')){reset();}
});

function reset(){
  board.fill(null);
  gameOver=false;
  aiThinking=false;
  winLine.classList.remove('show');
  var overlay=document.getElementById('result-overlay');
  overlay.classList.remove('show');
  overlay.setAttribute('aria-hidden','true');
  document.getElementById('tape1').hidden=true;
  document.getElementById('tape2').hidden=true;
  cells.forEach(function(cell,i){
    cell.className='cell';
    cell.removeAttribute('aria-disabled');
    cell.setAttribute('tabindex','0');
    cell.setAttribute('aria-label','Cell '+(i+1)+', empty');
  });
  announce('New game. Your turn.');
}

document.getElementById('btn-reset').addEventListener('click',reset);
reset();
})();
