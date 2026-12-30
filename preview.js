'use strict';
document.documentElement.classList.remove('no-js');
const one = (selector, parent = document) => parent.querySelector(selector);
const all = selector => Array.from(document.querySelectorAll(selector));
const reduced = matchMedia('(prefers-reduced-motion: reduce)');
const mobile = matchMedia('(max-width: 740px)');
const header = one('header');
const menu = one('.menu');
const pathFor = shot => 'images/preview/' + shot + '.png';
const clamp = n => Math.max(0, Math.min(1, n));

function toggleMenu(open) {
  header.classList.toggle('open', open);
  menu.setAttribute('aria-expanded', String(open));
}
menu.onclick = () => toggleMenu(!header.classList.contains('open'));
document.addEventListener('click', event => {
  if (!menu.contains(event.target)) toggleMenu(false);
});
document.addEventListener('keydown', event => {
  if (event.key === 'Escape' && header.classList.contains('open')) {
    toggleMenu(false);
    menu.focus();
  }
});

// All chart values are examples. The seven daily readings sum to the weekly total.
const days = ['Wed', 'Thu', 'Fri', 'Sat', 'Sun', 'Mon', 'Tue'];
const tokens = [42100, 80200, 53700, 74000, 18200, 31200, 68400];
const totals = [[43500,20700,4200],[204300,125900,37600]];
const tabs = all('.segments button');
const fmt = new Intl.NumberFormat('en-US');
function selectView(index) {
  tabs.forEach((button, i) => button.setAttribute('aria-pressed', String(i === index)));
  one('.readings').hidden = index === 2;
  one('.limits').hidden = index !== 2;
  if (index === 2) return;
  one('.total b').textContent = fmt.format(totals[index].reduce((a,b) => a+b));
  one('.total span').innerHTML = index ? '314K input<br>53.8K output' : '60K input<br>8.4K output';
  all('dd').forEach((row, i) => row.textContent = fmt.format(totals[index][i]));
  one('.plot').replaceChildren(...tokens.map((value, i) => {
    const col = document.createElement('div');
    const bar = document.createElement('i');
    bar.style.height = (value / 80200 * 70) + '%';
    bar.style.animationDelay = (i * 32) + 'ms';
    if (index) bar.style.background = '#aa96fa';
    col.title = days[i] + ' · ' + fmt.format(value);
    col.append(bar, days[i]);
    return col;
  }));
}
tabs.forEach((button, i) => button.onclick = () => selectView(i));
selectView(0);
const profiles = [
  ['personal@example.com', [72, '14 May, 22:10'], [45, '19 May, 08:00']],
  ['studio@example.com', [8, '14 May, 21:30'], [81, '18 May, 09:45']]
];
let profile = 0;
function account(delta) {
  profile = (profile + delta + profiles.length) % profiles.length;
  const [email, short, weekly] = profiles[profile];
  one('.account strong').textContent = email;
  one('.account span').textContent = (profile+1) + ' / ' + profiles.length;
  one('.meters').innerHTML = [short, weekly].map(([value, reset], i) =>
    '<div><b>' + (i ? 'Weekly' : '5h') + '<span>' + value + '% left</span></b>' +
    '<i style="--amount:' + value + '%"></i><small>Resets ' + reset + '</small></div>'
  ).join('');
}
all('.account button').forEach((button, i) => button.onclick = () => account(i ? 1 : -1));
account(0);

const rail = one('.rail');
const islands = all('.island');
function replay() {
  rail.classList.remove('replay');
  void rail.offsetWidth;
  islands.forEach((el,i) => el.style.setProperty('--delay', Math.abs(i - 3) * 38 + 'ms'));
  rail.classList.add('replay');
}
one('.rerun').onclick = replay;
replay();
const fly = one('.fly');
const preview = one('img',fly);
const views = all('[data-view]');
views.forEach(button => button.onclick = () => {
  const name = button.dataset.view;
  const tokens = name === 'usage';
  views.forEach(item => item.setAttribute('aria-pressed', String(button === item)));
  one('.usage').hidden = !tokens;
  fly.hidden = tokens;
  const title = button.getAttribute('aria-label');
  one('#selected').textContent = 'Showing ' + title;
  if (!tokens) {
    preview.alt = title;
    preview.src = pathFor(name);
    if (!reduced.matches) preview.animate([{opacity:0,transform:'translateY(18px) scale(.92)'},{opacity:1,transform:'none'}], {duration:320,easing:'cubic-bezier(.25,.85,.3,1.16)'});
  }
  if (mobile.matches && one('.showcase').getBoundingClientRect().top < header.offsetHeight)
    one('.showcase').scrollIntoView({block:'center'});
});

const modal = one('dialog');
function enlarge(url, title) {
  one('img',modal).src = url;
  one('img',modal).alt = title;
  one('p',modal).textContent = title;
  modal.showModal();
}
fly.onclick = () => enlarge(preview.src, preview.alt);
all('a.zoom').forEach(link => link.onclick = event => {
  if (event.metaKey || event.ctrlKey || event.shiftKey || !modal.showModal) return;
  event.preventDefault();
  enlarge(link.href, one('img',link)?.alt || link.textContent.trim());
});
one('button',modal).onclick = () => modal.close();
modal.onclick = event => { if (event.target === modal) modal.close(); };

// Select a chapter by its distance from the viewport center, in either direction.
const chapters = all('.chapters article');
const buttons = all('.steps button');
const scene = one('.scene');
const wall = one('.wall');
const canvas = one('.canvas');
const progress = one('.progress');
const hero = one('.hero');
const swatches = all('.swatch');
const layers = all('.horizon');
const motion = one('.motion');
let playing = !reduced.matches;
let background = 0;
function selectBackdrop(index) {
  background = index;
  swatches.forEach((button,i) => button.setAttribute('aria-pressed', String(i === index)));
  layers.forEach((layer,i) => layer.classList.toggle('current', i === index));
}
function changeMotion(enabled) {
  playing = enabled;
  const title = (playing ? 'Pause' : 'Play') + ' wallpaper';
  motion.setAttribute('aria-label', title);
  motion.title = title;
  one('path',motion).setAttribute('d',playing ? 'M8 5v14M16 5v14' : 'M7 4l12 8-12 8Z');
  wall.classList.toggle('moving',playing);
  if (!playing) wall.style.transform = 'none';
}
swatches.forEach((button,i) => button.onclick = () => selectBackdrop(i));
motion.onclick = () => changeMotion(!playing);
reduced.addEventListener('change',() => changeMotion(!reduced.matches));
one('.try-wall').onclick = event => {
  if (event.ctrlKey || event.metaKey || event.shiftKey) return;
  event.preventDefault();
  selectBackdrop((background+1) % swatches.length);
  swatches[background].focus({preventScroll:true});
  (mobile.matches ? one('.demo') : hero).scrollIntoView({block:mobile.matches ? 'center' : 'start'});
};
selectBackdrop(0);
changeMotion(playing);
if ('IntersectionObserver' in window) {
  new IntersectionObserver(([entry]) => wall.classList.toggle('offscreen', !entry.isIntersecting)).observe(hero);
}
let active = -1;
buttons.forEach((button,i) => button.onclick = () => chapters[i].scrollIntoView({block:'center'}));
function chapter(i) {
  if (active === i) return;
  active = i;
  const data = chapters[i].dataset;
  buttons.forEach((button, j) => button.setAttribute('aria-current', String(i === j)));
  const img = new Image();
  img.src = pathFor(data.shot);
  img.alt = data.caption;
  img.decode().catch(() => {}).then(() => {
    if (active !== i) return;
    scene.href = img.src;
    one('img',scene).replaceWith(img);
  });
  canvas.style.backgroundPosition = [77,92,68,52,85][i] + '% 50%';
}
let queued = false;
function update() {
  queued = false;
  const y = window.scrollY;
  const h = innerHeight;
  const distance = document.documentElement.scrollHeight - h;
  const heroHeight = hero.offsetHeight;
  const center = (h + header.offsetHeight) / 2;
  const positions = chapters.map(el => el.getBoundingClientRect());
  header.classList.toggle('scrolled', y > 12);
  progress.style.transform = 'scaleX(' + clamp(y / Math.max(distance,1)) + ')';
  const r = reduced.matches ? 0 : clamp(y / heroHeight);
  wall.style.transform = playing && r ? 'translateY(' + r * 18 + '%) scale(' + (1+r*.16) + ')' : 'none';
  rail.style.transform = 'translateY(' + r * (mobile.matches ? -10 : -36) + 'px) scale(' + (1-r*.075) + ')';
  if (!mobile.matches) {
    const distances = positions.map(p => Math.abs(p.top + p.height / 2 - center));
    chapter(distances.indexOf(Math.min(...distances)));
    const pos = positions[active];
    const phase = reduced.matches ? 0 : Math.min(1,Math.max(-1,(pos.top + pos.height / 2 - center) / pos.height));
    scene.style.transform = 'translateY(' + phase * 32 + 'px) scale(' + (1-Math.abs(phase)*.09) + ')';
  }
}
function schedule() {
  if (!queued) requestAnimationFrame(update);
  queued = true;
}
window.addEventListener('scroll',schedule,{passive:true});
window.addEventListener('resize',schedule);
reduced.addEventListener('change',schedule);
document.addEventListener('toggle',schedule,true);
window.addEventListener('load',schedule);
update();
if ('IntersectionObserver' in window) {
  const observer = new IntersectionObserver(entries => {
    for (const entry of entries) if (entry.isIntersecting) {
      entry.target.classList.add('seen');
      observer.unobserve(entry.target);
    }
  }, {rootMargin:'0px 0px -4%'});
  all('article, .collection .wrap, .setup>div, .setup li, .stable, .questions').forEach(el => {
    el.classList.add('reveal');
    observer.observe(el);
  });
  document.body.classList.add('ready');
}
