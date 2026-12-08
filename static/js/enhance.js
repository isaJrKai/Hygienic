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
  document.body.addEventListener("htmx:afterSwap", (event) => {
    if (event.target?.hasAttribute?.("data-payment-status") && event.target.querySelector?.('[data-terminal="true"]')) {
      event.target.removeAttribute("hx-trigger");
      event.target.removeAttribute("hx-get");
    }
  });
  document.body.addEventListener("click", async (event) => {
    const button = event.target.closest("[data-copy-target]");
    if (!button) return;
    const field = document.getElementById(button.getAttribute("data-copy-target"));
    if (!field) return;
    field.focus(); field.select();
    try {
      await navigator.clipboard.writeText(field.value);
      if (live) live.textContent = "Token copied. Keep it private.";
    } catch {
      if (live) live.textContent = "Select and copy the token manually.";
    }
  });
  document.body.addEventListener("cart:changed", () => { if (live) live.textContent = "Cart updated."; });
  document.body.addEventListener("htmx:responseError", () => {
    if (live) live.textContent = "That request could not be completed. Please try again.";
  });

  const readCookie = (name) => document.cookie.split(";").map((item) => item.trim()).find((item) => item.startsWith(name + "="))?.slice(name.length + 1);

  const csrfSignature = readCookie("hyg_csrf");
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
    const csrf = readCookie("hyg_csrf");
    if (csrf) event.detail.headers["x-csrf-token"] = decodeURIComponent(csrf);
  });
  const refreshSession = () => {
    const signature = readCookie("hyg_csrf");
    if (!signature) return;
    fetch("/session/refresh", { method: "POST", credentials: "same-origin", headers: { "x-csrf-token": decodeURIComponent(signature) } })
      .catch(() => { if (live) live.textContent = "Your session may have expired. Sign in again to continue."; })
      .finally(() => window.setTimeout(refreshSession, 45 * 60 * 1000));
  };
  if (readCookie("hyg_csrf")) window.setTimeout(refreshSession, 45 * 60 * 1000);
})();
