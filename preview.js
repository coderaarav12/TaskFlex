(() => {
  const motion = window.matchMedia('(prefers-reduced-motion: no-preference)');
  const ease = 'cubic-bezier(.22,.8,.24,1)';
  const running = new Set();

  function animate(element, frames, options) {
    if (!motion.matches || !element.animate) return;
    const animation = element.animate(frames, { easing: ease, ...options });
    running.add(animation);
    animation.onfinish = animation.oncancel = () => running.delete(animation);
  }
  motion.addEventListener('change', () => {
    if (!motion.matches) for (const animation of running) animation.cancel();
  });

  // Content stays readable without JS. Only animate on the first approach.
  if (motion.matches && 'IntersectionObserver' in window) {
    const reveal = new IntersectionObserver(entries => {
      let order = 0;
      for (const entry of entries) {
        if (!entry.isIntersecting) continue;
        const item = entry.target;
        reveal.unobserve(item);
        if (entry.boundingClientRect.top < 0 || item.matches(':focus-within')) continue;
        animate(item, [
          { transform: 'translateY(26px)', opacity: .08 },
          { transform: 'none', opacity: 1 }
        ], { duration: 720, delay: Math.min(order++, 3) * 65, fill: 'backwards' });
      }
    }, { rootMargin: '0px 0px -4% 0px' });
    const sections = '.gallery, .setup > *, .faq .shell > *, footer';
    document.querySelectorAll(sections).forEach(item => reveal.observe(item));
  }

  const menu = document.querySelector('#menu');
  const nav = document.querySelector('#navigation');
  menu.hidden = false;
  const menuOpen = () => menu.getAttribute('aria-expanded') === 'true';
  function setMenu(open) {
    menu.setAttribute('aria-expanded', String(open));
    menu.querySelector('use').setAttribute('href', open ? '#i-close' : '#i-menu');
    if (open) nav.querySelector('a').focus({ preventScroll: true });
  }
  menu.addEventListener('click', () => setMenu(!menuOpen()));
  document.addEventListener('click', event => {
    if (menuOpen() && !menu.contains(event.target)) setMenu(false);
  });
  document.addEventListener('focusin', event => {
    if (menuOpen() && !nav.contains(event.target) && event.target !== menu) setMenu(false);
  });

  const demo = document.querySelector('.demo');
  const modes = demo.querySelectorAll('[data-mode]');
  const popup = demo.querySelector('.popover');
  const title = popup.querySelector('#panel-title');
  const body = popup.querySelector('#panel-body');
  const closeButton = popup.querySelector('button');
  let active;

  function closePreview(returnFocus = true) {
    if (!active) return;
    const trigger = active;
    active = null;
    trigger.setAttribute('aria-expanded', 'false');
    popup.hidden = true;
    if (returnFocus) trigger.focus({ preventScroll: true });
  }

  // A sticky viewport is followed by 3 equal spans of native scroll distance.
  // No wheel handlers, timers or checkpoints. Reversing scroll retraces each pose.
  const tour = document.querySelector('.tour');
  const landscape = tour.querySelector('.landscape');
  const intro = landscape.querySelector('.intro');
  const features = tour.querySelector('.features');
  const cue = tour.querySelector('.tour-cue');
  const start = document.createElement('span');
  start.className = 'tour-start';
  const bar = demo.querySelector('.bar');
  const widgets = demo.querySelector('.widgets');
  const scenes = [...features.querySelectorAll('.scene')].map(item => ({
    item, art: item.querySelector('.illustration')
  }));
  const cards = [...features.querySelectorAll('.reading')];
  const dots = features.querySelectorAll('.reel-dots i');
  const sliders = features.querySelectorAll('.fader');
  const meters = features.querySelectorAll('.meter');
  const bluetooth = features.querySelector('.radios span:nth-child(2)');
  const stops = [.59, 1.55, 2.75];

  let travel = 280;
  let phone = false;
  const clamp = v => Math.min(1, Math.max(0, v));
  const smooth = (a, b, x) => {
    const n = clamp((x - a) / (b - a));
    return n * n * (3 - 2 * n);
  };
  let enabled = false;
  let offset = 0;
  let distance = 1;
  let progress = 0;
  let manual = null;
  let current = 0;
  let frame = 0;
  let lastTime = 0;

  function layout(index) {
    const name = modes[index].dataset.mode;
    if (demo.dataset.layout === name) return;
    demo.dataset.layout = name;
    modes.forEach((option, i) => option.setAttribute('aria-pressed', String(i === index)));
  }

  function drawBar(value) {
    // The active surface flows from a single rail into three groups, then individual tiles.
    const dock = Math.max(0, 1 - value);
    const tiles = Math.max(0, value - 1);
    const split = 1 - dock - tiles;
    demo.style.setProperty('--dock', dock);
    demo.style.setProperty('--split', split);
    demo.style.setProperty('--tiles', tiles);
    widgets.inert = window.innerWidth <= 565 && split < .35;
    layout(Math.round(value));
  }

  function drawStack(p) {
    const position = smooth(.31, .53, p) + smooth(.65, .92, p);
    cards.forEach((card, i) => {
      const delta = i - position;
      const depth = Math.abs(delta);
      const y = Math.sign(delta) * (Math.min(depth, 1) * 83 + Math.max(0, depth - 1) * 31);
      card.style.transform = 'translate(-50%, -50%) translateY(' + y + '%) rotateX(' +
        (-delta * 14) + 'deg) scale(' + (1 - .11 * depth) + ')';
      card.style.opacity = 1 - smooth(.05, 1.85, depth) * .97;
      card.style.zIndex = String(Math.round(100 - 40 * depth));
      dots[i].style.opacity = .24 + .76 * clamp(1 - depth);
      dots[i].style.transform = 'scale(' + (1 + .35 * clamp(1 - depth)) + ')';
    });
  }

  function fill(row, value) {
    const label = row.querySelector('b');
    const text = Math.round(value) + '%';
    if (label.textContent !== text) label.textContent = text;
    row.querySelector('i').style.width = value + '%';
  }

  function drawControls(p) {
    const on = smooth(1.21, 1.42, p);
    bluetooth.style.setProperty('--radio', 'rgba(128,214,255,' + (.1 + .9 * on) + ')');
    bluetooth.style.setProperty('--ink-color', on > .55 ? '#102239' : 'white');
    fill(sliders[0], 22 + 58 * smooth(1.15, 1.6, p));
    fill(sliders[1], 78 - 46 * smooth(1.41, 1.88, p));
  }

  function drawAccounts(p) {
    meters.forEach((meter, i) => {
      const begin = 2.005 + i * .12;
      fill(meter, Number(meter.dataset.value) * smooth(begin, begin + .47, p));
    });
  }

  function drawStory(p) {
    const depart = smooth(0, .17, p);
    const lift = depart * 70;
    const head = Math.min(offset, Math.max(0, scrollY));
    landscape.style.setProperty('--header-y', head + 'px');
    intro.style.clipPath = lift ? 'inset(' + lift + '% 0 0)' : 'none';
    intro.style.transform = 'translateY(' + (-lift) + '%)';
    intro.style.opacity = 1 - smooth(.035, .166, p);
    intro.inert = cue.inert = p > .122;
    landscape.style.setProperty('--guide', 1 - smooth(0, .09, p));
    landscape.style.setProperty('--scenery', smooth(.015, .25, p));
    landscape.style.setProperty('--travel', p / 3);
    scenes.forEach(({ item, art }, i) => {
      const first = i === 0;
      const last = i === 2;
      const enter = first ? smooth(.016, .29, p) : smooth(i - .19, i + .14, p);
      const leave = last ? 0 : smooth(i + .78, i + 1.11, p);
      const visibility = enter * (1 - leave);
      item.inert = p < (first ? .14 : i - .04) || (!last && p >= i + .96);
      item.style.visibility = visibility === 0 ? 'hidden' : 'visible';
      if (!visibility) return;

      // The incoming panel unfolds from the taskbar while the previous one recedes.
      const above = 1 - enter;
      const y = travel * (above - (phone ? .16 : .28) * leave);
      const x = (phone ? 0 : 12) * (above - leave);
      const scale = 1 - .68 * above - .27 * leave;
      art.style.opacity = Math.min(1, enter * 2.4) * (1 - smooth(.38, 1, leave));
      art.style.transform = 'translate(' + x + '%, ' + y + 'px) perspective(800px) rotateX(' +
        (above * 31 - leave * 17) + 'deg) scale(' + scale + ')';
      if (i === 0) drawStack(p);
      if (i === 1) drawControls(p);
      if (i === 2) drawAccounts(p);
    });
  }

  function render(now) {
    frame = 0;
    if (!enabled) return;
    const target = clamp((scrollY - offset) / distance) * 3;
    if (target > .005) manual = null;
    // Dampen discrete mouse-wheel steps without changing the browser's scroll position.
    const dt = Math.min(36, Math.max(1, now - lastTime));
    lastTime = now;
    const blend = 1 - Math.exp(-dt / 55);
    progress += (target - progress) * blend;
    if (Math.abs(target - progress) < .0005) progress = target;
    const desired = manual ?? (smooth(.75, 1.25, progress) + smooth(1.75, 2.25, progress));
    current += (desired - current) * (1 - Math.exp(-dt / (manual === null ? 40 : 95)));
    if (Math.abs(desired - current) < .001) current = desired;
    drawStory(progress);
    drawBar(current);
    if (target !== progress || desired !== current) frame = requestAnimationFrame(render);
    else lastTime = 0;
  }

  function schedule() {
    if (enabled && !frame) {
      lastTime = performance.now() - 16;
      frame = requestAnimationFrame(render);
    }
  }

  function measure() {
    if (!enabled) return;
    const height = landscape.offsetHeight;
    offset = Math.max(0, height - window.innerHeight);
    distance = tour.offsetHeight - height;
    landscape.style.setProperty('--offset', offset + 'px');
    landscape.style.setProperty('--foot', height - demo.offsetTop - bar.offsetTop + 22 + 'px');
    phone = innerWidth <= 760;
    const art = scenes[0].art;
    travel = demo.offsetTop + bar.offsetTop + bar.offsetHeight / 2 -
      (features.offsetTop + art.offsetTop + art.offsetHeight / 2);
    start.style.top = (offset + distance * stops[0] / 3 + 32) + 'px';
    schedule();
  }

  function configureTour() {
    // Short landscape screens, large zoom, and reduced motion keep the linear page.
    const possible = motion.matches && innerHeight >= 600 && innerWidth >= 320 &&
      CSS.supports('position', 'sticky') && CSS.supports('height', '100svh');
    if (enabled === possible) return measure();
    enabled = possible;
    tour.classList.toggle('touring', enabled);
    cue.hidden = !enabled;
    if (enabled) {
      features.removeAttribute('id');
      start.id = 'features';
      tour.append(start);
      landscape.insertBefore(features, demo);
      measure();
      progress = clamp((scrollY - offset) / distance) * 3;
    } else {
      start.remove();
      features.id = 'features';
      tour.append(features);
      intro.inert = widgets.inert = false;
      intro.style.removeProperty('opacity');
      intro.style.removeProperty('transform');
      intro.style.removeProperty('clip-path');
      for (const { item } of scenes) {
        item.inert = false;
        item.style.removeProperty('visibility');
      }
      manual = null;
      progress = current = 0;
      layout(0);
    }
  }

  window.addEventListener('scroll', () => {
    if (!enabled) return;
    if (active && !document.querySelector('dialog[open]')) closePreview(false);
    schedule();
  }, { passive: true });
  window.addEventListener('resize', configureTour);
  motion.addEventListener('change', configureTour);
  configureTour();
  document.fonts.ready.then(measure);
  if ('ResizeObserver' in window) new ResizeObserver(measure).observe(landscape);

  modes.forEach((mode, i) => {
    mode.addEventListener('click', () => {
      closePreview(false);
      if (!enabled) return layout(i);
      if (progress > .005 || scrollY > offset + 1) {
        window.scrollTo({ top: offset + distance * stops[i] / 3, behavior: 'smooth' });
      } else {
        manual = i;
        schedule();
      }
    });
  });

  function positionPreview() {
    if (!active) return;
    if (!active.offsetWidth) return closePreview(false);
    const bounds = demo.getBoundingClientRect();
    const target = active.getBoundingClientRect();
    const middle = target.left + target.width / 2 - bounds.left;
    popup.style.left = Math.max(0, Math.min(bounds.width - popup.offsetWidth, middle - popup.offsetWidth / 2)) + 'px';
  }

  function element(tag, text, parent = body) {
    const el = document.createElement(tag);
    el.textContent = text;
    parent.append(el);
    return el;
  }

  function calendar() {
    const today = new Date();
    title.textContent = today.toLocaleDateString('en-US', { month: 'long', year: 'numeric' });
    const year = today.getFullYear();
    const month = today.getMonth();
    const first = new Date(year, month, 1).getDay();
    const last = new Date(year, month + 1, 0).getDate();
    const grid = element('div', '');
    grid.className = 'month';
    for (const day of ['Su', 'Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa']) element('b', day, grid);
    for (let i = 1; i <= last; i++) {
      const cell = element(i === today.getDate() ? 'strong' : 'span', i, grid);
      if (i === 1) cell.style.gridColumn = String(first + 1);
      if (i === today.getDate()) cell.setAttribute('aria-current', 'date');
    }
  }

  function pins() {
    title.textContent = active.getAttribute('aria-label');
    const group = active.parentElement;
    const status = element('p', '');
    status.setAttribute('aria-live', 'polite');
    const controls = element('div', '');
    controls.className = 'move';
    const left = element('button', '← Move left', controls);
    const right = element('button', 'Move right →', controls);
    function refresh() {
      const buttons = [...group.querySelectorAll('[data-panel="pin"]')];
      const index = buttons.indexOf(active);
      left.disabled = index === 0;
      right.disabled = index === buttons.length - 1;
      status.textContent = 'Pinned app ' + (index + 1) + ' of ' + buttons.length + ' in this preview';
      if (document.activeElement === document.body) closeButton.focus({ preventScroll: true });
      positionPreview();
    }
    function swap(first, second) {
      // Start from the current visual positions even if the last move is in flight.
      const pair = [first, second];
      const start = pair.map(pin => pin.getBoundingClientRect().left);
      for (const pin of pair) pin.getAnimations().forEach(effect => {
        if (effect.id === 'reorder') effect.cancel();
      });
      group.insertBefore(second, first);
      refresh();
      pair.forEach((pin, index) => {
        const dx = start[index] - pin.getBoundingClientRect().left;
        animate(pin, [
          { transform: 'translateX(' + dx + 'px)' },
          { transform: 'translate(' + dx * .42 + 'px,' + (pin === active ? -6 : 4) + 'px)', offset: .5 },
          { transform: 'none' }
        ], { id: 'reorder', duration: 410 });
      });
    }
    left.addEventListener('click', () => swap(active.previousElementSibling, active));
    right.addEventListener('click', () => swap(active, active.nextElementSibling));
    refresh();
  }

  function openPreview(trigger) {
    if (active === trigger) return closePreview();
    closePreview(false);
    active = trigger;
    active.setAttribute('aria-expanded', 'true');
    body.replaceChildren();
    const panel = trigger.dataset.panel;
    if (panel === 'pin') {
      pins();
    } else if (panel === 'forecast') {
      title.textContent = 'Weather preview';
      for (const [day, weather, temp] of [['Today', 'Partly cloudy', '22°C'], ['Tomorrow', 'Sunny', '24°C'], ['In two days', 'Light rain', '20°C']]) {
        const row = element('div', '');
        row.className = 'forecast';
        for (const value of [day, weather, temp]) element('span', value, row);
      }
      element('p', 'Sample forecast');
    } else if (panel === 'calendar') {
      calendar();
    } else {
      title.textContent = { start: 'Start menu', cpu: 'Processor', quick: 'Quick controls' }[panel] + ' screenshot';
      const image = element('img', '');
      image.alt = document.querySelector('.stage [data-view="' + panel + '"] img').alt;
      image.src = 'images/' + panel + '.png';
    }
    popup.hidden = false;
    positionPreview();
    closeButton.focus({ preventScroll: true });
    if (popup.getBoundingClientRect().top < 0) popup.scrollIntoView({ block: 'center' });
  }

  for (const trigger of demo.querySelectorAll('[data-panel]')) {
    trigger.setAttribute('aria-haspopup', 'dialog');
    trigger.setAttribute('aria-expanded', 'false');
    trigger.addEventListener('click', () => openPreview(trigger));
  }
  closeButton.addEventListener('click', () => closePreview());
  for (const eventName of ['click', 'focusin']) {
    document.addEventListener(eventName, event => {
      if (active && !popup.contains(event.target) && !active.contains(event.target)) closePreview(false);
    });
  }
  document.addEventListener('keydown', event => {
    if (event.key !== 'Escape') return;
    if (menuOpen()) {
      setMenu(false);
      menu.focus();
    }
    closePreview();
  });
  window.addEventListener('resize', positionPreview);

  const time = document.querySelector('#time');
  const date = document.querySelector('#date');
  function tick() {
    const now = new Date();
    time.textContent = now.toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' });
    date.textContent = now.toLocaleDateString('en-GB', { weekday: 'short', day: 'numeric', month: 'short' });
    setTimeout(tick, 60000 - (now.getTime() % 60000));
  }
  tick();

  const player = demo.querySelector('audio');
  const media = demo.querySelector('.music');
  function updatePlayer() {
    media.setAttribute('aria-pressed', String(!player.paused));
    media.title = (player.paused ? 'Play' : 'Pause') + ' Evening Light audio preview';
  }
  player.addEventListener('play', updatePlayer);
  player.addEventListener('pause', updatePlayer);
  media.addEventListener('click', async () => {
    if (!player.paused) return player.pause();
    try {
      await player.play();
    } catch {
      media.querySelector('small').textContent = 'Audio unavailable';
      updatePlayer();
    }
  });
  window.matchMedia('(max-width: 760px)').addEventListener('change', () => {
    player.pause();
    setMenu(false);
  });
})();
