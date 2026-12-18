# Hygienic UI/UX audit remediation

**Date:** 18 December 2026  
**Source:** Hygienic Front-End Error Report and subsequent source-level review.  
**Working branch:** `fix/hygienic-complete-preview`  
**Consolidated review:** [PR #12](https://github.com/isaJrKai/Hygienic/pull/12)

This record maps the reported A–E findings to the implementation changes. It is a source-level remediation record; it is not a claim that every signed-in role flow has passed manual browser testing.

## A. Broken functionality and navigation

| Finding | Remediation |
|---|---|
| A1 — Missing component CSS | Added dedicated styles for inventory rows/actions, specialist availability rules, product image upload, service creation, seller product cards, product detail gallery, compact cart actions and the large homepage search form. Dynamic status pills now use semantic status selectors. |
| A2 — Mobile navigation absent | Added a responsive mobile menu with Shop, Account, Specialists and For shops & specialists destinations. |
| A3 — Shop settings link incorrect | Shop dashboard now links to `/shop/settings`; settings is also present in the seller workspace navigation. |
| A4 — Workspaces/settings hard to find | Seller and specialist workspace navigation is persistent within those workspaces. Account now reveals seller/professional workspaces only when the corresponding private profile exists. |
| A5 — Hard-coded category URL | Removed the hard-coded `skin-body` slug from shared navigation. The promoted Skin & body item is rendered only when that domain exists in the live API taxonomy, and the link uses its current returned slug; the same dynamic item appears in the mobile menu. |
| A6 — Booking loses specialist context | The sign-in return path now preserves the selected specialist, service query and service anchor. The sign-in callback validates the return path as a same-site path. |
| A7 — Empty domain parameter | Category links use `URLSearchParams` and only include a domain when one is selected. |

## B. Content, trust and identity

| Finding | Remediation |
|---|---|
| B1 — Internal infrastructure language | Removed user-facing Rust API, Supabase policy and server-calculation wording from checkout, product submission, stock controls and seller balance presentation. Upload failures now use customer/seller-facing copy rather than storage-provider error details. |
| B2 — Homepage overload | Removed the repeated hero-bottom strip and one redundant trust statement. The hero now prioritises one headline, one supporting line, search and one concise assurance. |
| B3 — Repeated page introductions | Revised cart, checkout, addresses, consultations, account and partner copy to give each page a distinct purpose and wording. |
| B4 — Washing-machine hero illustration | Removed the CSS-drawn washing-machine hero from the homepage and replaced it with hand-hygiene editorial photography already listed in the approved image-source record. The lower care panel uses the recorded body-care and menstrual-care images. Product catalogue images remain seller-owned. |
| B5 — Unsupported trust/count claims | Removed the unconditional “VERIFIED SPECIALIST” label and unsupported “approved shops / no guesswork” copy. The specialist list tells visitors that a maximum of 12 profiles are shown; discovery identifies the 48-item cap. |
| B6 — Naming and taxonomy language | Standardised the public wordmark to “Hygienic”, aligned partner navigation labels, removed the hard-coded category shortcut and replaced a raw domain slug in the product breadcrumb with a human-readable Shop link. |

## C. Usability and accessibility

| Finding | Remediation |
|---|---|
| C1 — Page heading hierarchy | Shop products and orders use page-level h1 headings. Cart, checkout, addresses and consultations use the dedicated page-heading layout rather than the discovery heading. Empty checkout and specialist workspace states also have a page-level heading. |
| C2 — Account styles used as workspace foundation | Seller and specialist workspaces now use workspace-specific welcome/section classes and layout styles. |
| C3 — Small supporting text | Established a 16px body baseline and raised supporting labels/metadata used in the audited forms, status, booking, privacy and workspace components. |
| C4 — Error and notice states too similar | Errors, success notices and payment warnings use separate semantic colours, borders, readable text and visual markers. Existing alert/status roles remain in place. |
| C5 — Cart quantity read-only | Added increase/decrease controls and removal feedback. Updates use the existing authenticated absolute-quantity endpoint; the UI respects the 50-unit API limit and currently available stock, while the API remains authoritative. |
| C6 — Empty-state fragmentation | Checkout now uses the shared EmptyState component. It distinguishes an empty bag from an unavailable cart service instead of describing an unknown cart as empty. |
| C7 — Product image accessibility | Product-card images now have meaningful alt text and their links have a product-specific accessible name. Cart thumbnails also use product names as alt text. |
| C8 — Booking slot styles compete | Appointment choices are native buttons with a dedicated `appointment-slot` style owner, selected/disabled states and global keyboard focus treatment. |

## D. CSS architecture

The CSS entry point now declares explicit `legacy`, `hygienic.tokens` and `hygienic.components` cascade layers. Preserved page-layout rules are isolated in `web/src/app/legacy.css`, while `globals.css` is the token/component entry point. The three blues and neutral surfaces are defined as semantic tokens. Shared button, search, wordmark and header-sign-in styles have one canonical component definition. Confirmed-dead washer-hero rules, unused decorative art and the audited obsolete selectors were removed. The desktop/mobile header height is now defined in the component layer.

Existing page-specific layout rules remain isolated in the legacy layer to avoid an unverified wholesale layout rewrite. The migration boundary is explicit: new design-system styles belong in `globals.css` under `hygienic.components`, not in `legacy.css`.

## E. Frontend/source boundaries

The repository map is recorded in [HYGIENIC_FRONTEND_SOURCE_MAP.md](HYGIENIC_FRONTEND_SOURCE_MAP.md).

- `web/` is the Next.js Vercel storefront and shopper/seller/specialist experience.
- `frontend/` is the Tailwind/HTMX source used by the Axum/Askama application.
- `static/` is the generated asset output served by Axum.
- `crates/hygienic-web/` is a compiled Askama dependency of the active Rust API.
- `part3-source/` is explicitly uncompiled staging material and remains quarantined pending a separate file-by-file reconciliation.

The Admin/operations interface is served by the Axum/Askama application, not by the Next.js Vercel project. Its legacy CSS source and generated asset tokens were aligned with the three-blue identity; a Vercel storefront preview does not itself deploy or display the separate Admin service.

## Verification boundary

The code paths and API contract were inspected, and the change set is pushed to PR #12. Automated checks are running against the consolidated PR head. Manual visual inspection with authenticated customer, seller and specialist accounts remains distinct from source checks.

The Vercel project has returned its free-plan daily deployment quota error (`api-deployments-free-per-day` / build-rate-limit). No production deployment was made. A fresh Vercel preview requires the project/account deployment limit to be cleared or upgraded; the preview cannot be truthfully marked ready while Vercel rejects deployment creation.
