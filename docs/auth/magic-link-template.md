# Legacy Hygienic magic-link template

> This flow is retained for compatibility with sign-in emails issued before the email OTP switch. The current sign-in form uses a six-digit email code. See [email OTP setup](./email-otp-setup.md) for the active configuration.

The old magic-link flow redirected to `/auth/confirm` and required the Supabase Magic Link template to build a direct link with `{{ .TokenHash }}`. The confirmation page only verified the token after the customer pressed **Continue to Hygienic**, preventing email security scanners from consuming the link automatically.

The `/auth/confirm` page and PKCE callback remain in the application so that any still-valid links issued before the OTP migration can complete. Do not use the old template as the active OTP template.
