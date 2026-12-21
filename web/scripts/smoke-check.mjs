import assert from "node:assert/strict";

const base = process.env.SMOKE_BASE_URL ?? "http://127.0.0.1:3030";
const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function get(path) {
  const response = await fetch(new URL(path, base), {
    headers: { accept: "text/html" },
    signal: AbortSignal.timeout(8_000),
  });
  return response;
}

let ready = false;
for (let attempt = 0; attempt < 30; attempt += 1) {
  try {
    const response = await get("/sign-in");
    if (response.ok) {
      ready = true;
      break;
    }
  } catch {
    // The production server may still be starting.
  }
  await delay(1_000);
}
assert.ok(ready, "Next.js production server did not become ready");

for (const path of ["/", "/sign-in", "/discover", "/services", "/specialists", "/shop"]) {
  const response = await get(path);
  assert.equal(response.status, 200, `${path} should return HTTP 200`);
  assert.match(
    response.headers.get("content-type") ?? "",
    /text\/html/i,
    `${path} should return HTML`,
  );

  const html = await response.text();
  assert.match(html, /<!doctype html>/i, `${path} should render a document`);

  const csp = response.headers.get("content-security-policy") ?? "";
  assert.ok(csp.includes("default-src 'self'"), `${path} should send a restrictive CSP`);
  assert.ok(csp.includes("frame-ancestors 'none'"), `${path} should block framing`);
  assert.ok(csp.includes("object-src 'none'"), `${path} should disable plug-in content`);
  if (path === "/sign-in") {
    const nonce = csp.match(/'nonce-([^']+)'/)?.[1];
    assert.ok(nonce, "sign-in CSP should contain a fresh script nonce");
    assert.ok(
      html.includes(`nonce="${nonce}"`),
      "Next.js scripts should carry the same nonce as the sign-in CSP",
    );
    const scriptSource = csp.split(";").find((item) => item.trim().startsWith("script-src")) ?? "";
    assert.ok(
      !scriptSource.includes("'unsafe-inline'"),
      "sign-in script policy must not fall back to unsafe-inline",
    );
  } else if (path === "/shop") {
    const nonce = csp.match(/'nonce-([^']+)'/)?.[1];
    assert.ok(nonce, "personalised shop landing should use a script nonce");
    assert.ok(html.includes(`nonce="${nonce}"`),
      "shop landing scripts should carry the response nonce");
    const scriptSource = csp.split(";").find((item) => item.trim().startsWith("script-src")) ?? "";
    assert.ok(!scriptSource.includes("'unsafe-inline'"),
      "shop landing script policy must not allow unsafe-inline");
  } else if (path === "/") {
    assert.ok(csp.includes("script-src 'self' 'unsafe-inline'"),
      "static public routes should retain the deliberate non-nonce CSP fallback");
  }

  for (const [header, expected] of [
    ["strict-transport-security", "max-age=31536000"],
    ["x-content-type-options", "nosniff"],
    ["x-frame-options", "DENY"],
    ["referrer-policy", "strict-origin-when-cross-origin"],
  ]) {
    assert.equal(
      response.headers.get(header)?.toLowerCase(),
      expected.toLowerCase(),
      `${path} should send ${header}`,
    );
  }
}
for (const path of [
  "/account",
  "/account/addresses",
  "/account/appointments",
  "/account/consultations",
  "/cart",
  "/checkout",
  "/shop/dashboard",
  "/shop/register",
  "/specialist/dashboard",
  "/specialists/apply",
  "/services/manage",
]) {
  const response = await fetch(new URL(path, base), {
    redirect: "manual",
    headers: { accept: "text/html" },
    signal: AbortSignal.timeout(8_000),
  });
  assert.equal(
    response.status,
    307,
    `${path} should redirect unauthenticated visitors to sign-in`,
  );
  assert.match(
    response.headers.get("location") ?? "",
    /\/sign-in\?next=/,
    `${path} should retain its safe destination in the sign-in redirect`,
  );
  assert.ok(
    (response.headers.get("content-security-policy") ?? "").includes("frame-ancestors 'none'"),
    `${path} should send CSP even when redirecting an unauthenticated visitor`,
  );
}
console.log(
  "Production smoke checks passed: public routes, protected-route redirects, and security headers.",
);
