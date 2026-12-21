# Hygienic magic-link email template

The app now sends magic links to `/auth/confirm`. To prevent email security scanners from consuming the one-time token before the customer opens the email, the Supabase **Magic Link** template must link directly to the app with the token hash. Do not use `{{ .ConfirmationURL }}` for this template.

In Supabase Dashboard → Authentication → Email Templates → Magic Link, keep the existing subject and replace the message body with:

```html
<h2>Your Hygienic sign-in link</h2>
<p>Use the button below to finish signing in to Hygienic.</p>
<p><a href="{{ .RedirectTo }}&amp;token_hash={{ .TokenHash }}&amp;type=email">Continue to Hygienic</a></p>
<p>If you did not request this link, you can ignore this email.</p>
```

The `RedirectTo` supplied by Hygienic already contains the safe in-app destination (including a pending shopping-bag action). The app displays a confirmation page and only calls `verifyOtp` after the customer presses **Continue to Hygienic**. Automated link scanners can load the page without consuming the token.

The app also accepts existing PKCE `code` links during the template transition. After saving the template, request a new link for the final verification; previously issued links are single-use and should not be reused.
