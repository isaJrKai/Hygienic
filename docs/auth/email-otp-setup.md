# Hygienic email OTP setup

Hygienic's sign-in form uses a six-digit email one-time password (OTP), not a magic link. The client sends the code with `signInWithOtp` and verifies it with `verifyOtp({ email, token, type: "email" })`. The requested `next` path remains in the sign-in page URL and is restored after verification, including a pending shopping-bag destination.

## Supabase templates

Supabase chooses the email template based on the account's confirmation state. To send a code for both existing and new customers, include `{{ .Token }}` in **both** templates:

1. **Authentication → Emails → Templates → Magic link or OTP**
2. **Authentication → Emails → Templates → Confirm sign up**

Use this body for **Magic link or OTP**:

```html
<h2>Your Hygienic sign-in code</h2>
<p>Enter this six-digit code in Hygienic to finish signing in:</p>
<p style="font-size:28px;font-weight:700;letter-spacing:6px">{{ .Token }}</p>
<p>If you did not request this code, you can ignore this email.</p>
```

Use this body for **Confirm sign up**:

```html
<h2>Verify your Hygienic email</h2>
<p>Enter this six-digit code in Hygienic to verify your email address:</p>
<p style="font-size:28px;font-weight:700;letter-spacing:6px">{{ .Token }}</p>
<p>If you did not create a Hygienic account, you can ignore this email.</p>
```

The key variable is `{{ .Token }}`. Do not leave a `{{ .ConfirmationURL }}` sign-in link in either template if the desired experience is code-only. Supabase documents that the Confirm sign up template is used for new or unconfirmed addresses when email confirmation is enabled; the Magic link or OTP template is used for already-confirmed users.

## Email delivery requirement

The application code and templates do not deliver email by themselves. Supabase's default email service is for testing: it restricts delivery to project-team addresses and has a low sending limit. For real Hygienic customers, configure a custom SMTP sender or a Supabase Send Email Hook. This can be done on the Supabase Free plan; the email provider may have its own free-tier limits.

Do not commit SMTP credentials, provider API keys, or sender secrets to this repository. Configure them only in the Supabase project settings or the provider's secure secret store.

## Verification checklist

- Request a code using an existing confirmed email address. The Magic link or OTP template should send a six-digit code.
- Request a code using a new email address. The Confirm sign up template should also send a six-digit code.
- Enter the newest six-digit code in Hygienic. A valid code should establish a Supabase session.
- Confirm the user returns to the original safe destination. When sign-in was started from a pending bag action, confirm the bag intent is still present.
- Confirm an incorrect or expired code displays an error and does not create an authenticated session.

Supabase's default email OTP validity is one hour, and another code request is rate-limited for 60 seconds by default. Avoid exposing or logging OTP values.
