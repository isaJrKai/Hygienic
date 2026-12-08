(() => {
  if (!window.htmx) return;
  window.htmx.config.allowEval = false;
  window.htmx.config.allowScriptTags = false;
  window.htmx.config.historyCacheSize = 10;
  const live = document.getElementById("live-region");
  document.body.addEventListener("htmx:afterSwap", (event) => {
    const message = event.target?.getAttribute?.("data-announce");
    if (live && message) live.textContent = message;
  });
  document.body.addEventListener("htmx:responseError", () => {
    if (live) live.textContent = "That request could not be completed. Please try again.";
  });
})();
