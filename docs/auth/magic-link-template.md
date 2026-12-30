# Hygienic magic-link email templates

Hygienic uses Supabase PKCE with `@supabase/ssr`. For email links, use the token hash rather than the legacy `{{ .ConfirmationURL }}` URL. This avoids requiring the browser that opens the email to have the original PKCE verifier.

In Supabase Dashboard → Authentication → Email Templates, update **both** templates below. Supabase may use the Magic Link template for an existing confirmed account and Confirm Signup for a new or unconfirmed account.

## Magic Link

Replace the message body with:

```html
<h2>Your Hygienic sign-in link</h2>
<p>Use the button below to finish signing in to Hygienic.</p>
<p><a href="{{ .RedirectTo }}&amp;token_hash={{ .TokenHash }}&amp;type=email">Continue to Hygienic</a></p>
<p>If you did not request this link, you can ignore this email.</p>
```

## Confirm Signup

Replace the message body with:

```html
<h2>Confirm your Hygienic account</h2>
<p>Use the button below to confirm your email address and finish creating your account.</p>
<p><a href="{{ .RedirectTo }}&amp;token_hash={{ .TokenHash }}&amp;type=signup">Confirm email and continue</a></p>
<p>If you did not request a Hygienic account, you can ignore this email.</p>
```

The app sends users to `/auth/confirm` with a safe in-app `next` destination. The confirmation page waits for the user to press **Continue to Hygienic** before calling `verifyOtp`, so automated email security scanners do not consume the one-time token. It reads the `type` parameter so both existing-account magic links (`email`) and new-account confirmation links (`signup`) are verified correctly.

Do not use `{{ .ConfirmationURL }}` in these templates. It creates the legacy redirect/code flow and can fail with “PKCE code verifier not found in storage” when the email opens in a browser context that does not contain the verifier cookie.

After saving both templates, request a **new** sign-in email. Previously issued links are single-use and should not be reused. Ensure Supabase Authentication → URL Configuration allows `https://hygienic-web.vercel.app/auth/confirm` as a redirect URL.
