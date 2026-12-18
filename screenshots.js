const viewer = document.querySelector("#screenshot-viewer");
const title = document.querySelector("#screenshot-viewer-title");
const image = document.querySelector("#screenshot-viewer-image");

if (typeof viewer.showModal === "function") {
  const links = document.querySelectorAll('main a[href^="images/"]');
  let opener;

  for (const link of links) {
    const thumbnail = link.querySelector("img");
    if (!thumbnail) continue;

    link.setAttribute("aria-haspopup", "dialog");
    link.addEventListener("click", (event) => {
      if (event.defaultPrevented || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;

      event.preventDefault();
      opener = link;
      title.textContent = link.getAttribute("aria-label").replace(/^View the full /, "");
      image.alt = thumbnail.alt;
      image.src = link.href;
      viewer.showModal();
    });
  }

  viewer.addEventListener("click", (event) => {
    if (event.target === viewer) viewer.close();
  });

  viewer.addEventListener("close", () => {
    opener?.focus({ preventScroll: true });
    opener = null;
  });
}
