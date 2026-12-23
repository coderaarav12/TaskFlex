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
    const sections = '.features > :is(h2, p), .columns article, .gallery, .setup > *, .faq .shell > *, footer';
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

  for (const mode of modes) {
    mode.addEventListener('click', () => {
      closePreview(false);
      demo.dataset.layout = mode.dataset.mode;
      for (const option of modes) option.setAttribute('aria-pressed', String(mode === option));
    });
  }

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
