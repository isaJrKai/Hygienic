(() => {
  const htmx = window.htmx;
  if (!htmx) return;
  htmx.config.allowEval = false;
  htmx.config.allowScriptTags = false;
  htmx.config.historyCacheSize = 10;
  const live = document.getElementById("live-region");
  document.body.addEventListener("htmx:afterSwap", (event) => {
    const message = event.target?.getAttribute?.("data-announce");
    if (live && message) live.textContent = message;
  });
  document.body.addEventListener("htmx:afterSwap", (event) => {
    if (event.target?.hasAttribute?.("data-payment-status") && event.target.querySelector?.('[data-terminal="true"]')) {
      event.target.removeAttribute("hx-trigger");
      event.target.removeAttribute("hx-get");
    }
  });
  document.body.addEventListener("cart:changed", () => { if (live) live.textContent = "Cart updated."; });
  document.body.addEventListener("htmx:responseError", () => {
    if (live) live.textContent = "That request could not be completed. Please try again.";
  });

  const readCookie = (name) => document.cookie.split(";").map((item) => item.trim()).find((item) => item.startsWith(name + "="))?.slice(name.length + 1);

  const csrfSignature = readCookie("hyg_csrf_sig");
  if (csrfSignature) {
    document.querySelectorAll('form[method="post"]').forEach((form) => {
      if (!form.querySelector('input[name="csrf_token"]')) {
        const input = document.createElement("input");
        input.type = "hidden"; input.name = "csrf_token"; input.value = decodeURIComponent(csrfSignature);
        form.appendChild(input);
      }
    });
  }
  document.body.addEventListener("htmx:configRequest", (event) => {
    const csrf = readCookie("hyg_csrf_sig");
    if (csrf) event.detail.headers["x-csrf-token"] = decodeURIComponent(csrf);
  });
  const refreshSession = () => {
    const signature = readCookie("hyg_csrf_sig");
    if (!signature) return;
    fetch("/session/refresh", { method: "POST", credentials: "same-origin", headers: { "x-csrf-token": decodeURIComponent(signature) } })
      .catch(() => { if (live) live.textContent = "Your session may have expired. Sign in again to continue."; })
      .finally(() => window.setTimeout(refreshSession, 45 * 60 * 1000));
  };
  if (readCookie("hyg_csrf_sig")) window.setTimeout(refreshSession, 45 * 60 * 1000);
})();
