(() => {
  const links = [...document.querySelectorAll('[data-slide]')];
  const slides = [...document.querySelectorAll('.stage [data-view]')];
  const caption = document.querySelector('.caption');
  const viewer = document.querySelector('dialog');
  const image = viewer.querySelector('img');
  const zoom = image.parentElement;
  const frame = zoom.parentElement;
  const heading = viewer.querySelector('h2');
  const originals = [...slides, document.querySelector('.installer')];
  let opener;
  let index;

  const plainClick = event => !(event.defaultPrevented || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey);

  const stage = document.querySelector('.stage');
  const motion = window.matchMedia('(prefers-reduced-motion: no-preference)');
  let selected = 0;
  let displayed = 0;

  function fadePrevious() {
    stage.querySelector('.outgoing')?.remove();
    if (!motion.matches) return;
    const outgoing = document.createElement('div');
    outgoing.className = 'outgoing';
    outgoing.setAttribute('aria-hidden', 'true');
    outgoing.append(slides[displayed].querySelector('img').cloneNode());
    stage.append(outgoing);
    const clear = () => outgoing.remove();
    outgoing.addEventListener('animationend', clear, { once: true });
    outgoing.addEventListener('animationcancel', clear, { once: true });
    setTimeout(clear, 500);
  }

  links.forEach((link, i) => {
    link.addEventListener('click', async event => {
      if (!plainClick(event)) return;
      event.preventDefault();
      selected = i;
      for (const option of links) option.removeAttribute('aria-current');
      link.setAttribute('aria-current', 'true');
      if (displayed === i) return;
      const next = slides[i].querySelector('img');
      next.loading = 'eager';
      // Keep the current image on screen until the chosen one can be painted.
      try { await next.decode(); } catch { /* The original link and alt text still work. */ }
      if (selected !== i || displayed === i) return;
      fadePrevious();
      slides[displayed].hidden = true;
      slides[i].hidden = false;
      displayed = i;
      caption.textContent = next.alt;
    });
  });

  if (typeof viewer.showModal !== 'function') return;
  function show(next) {
    index = (next + originals.length) % originals.length;
    const original = originals[index];
    frame.classList.remove('zoomed');
    zoom.setAttribute('aria-pressed', 'false');
    frame.scrollTo(0, 0);
    heading.textContent = links[index]?.textContent || 'TaskFlex Setup';
    image.alt = original.querySelector('img').alt;
    image.src = original.href;
  }

  for (const link of document.querySelectorAll('[data-view]')) {
    link.setAttribute('aria-haspopup', 'dialog');
    link.addEventListener('click', event => {
      if (!plainClick(event)) return;
      event.preventDefault();
      opener = link;
      show(originals.findIndex(item => item.dataset.view === link.dataset.view));
      viewer.showModal();
    });
  }
  viewer.querySelector('.prev').addEventListener('click', () => show(index - 1));
  viewer.querySelector('.next').addEventListener('click', () => show(index + 1));
  viewer.addEventListener('keydown', event => {
    if (frame.classList.contains('zoomed')) return;
    if (event.key === 'ArrowLeft') show(index - 1);
    if (event.key === 'ArrowRight') show(index + 1);
  });
  zoom.addEventListener('click', () => {
    zoom.setAttribute('aria-pressed', String(frame.classList.toggle('zoomed')));
  });
  viewer.addEventListener('click', event => {
    if (event.target === viewer) viewer.close();
  });
  viewer.addEventListener('close', () => {
    opener?.focus({ preventScroll: true });
    opener = null;
  });
})();
