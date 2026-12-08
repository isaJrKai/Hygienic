# Part 5 — Frontend Architecture Notes

## Dependency boundary

The Part 5 source outline proposed that `hygienic-web` depend on `hygienic-api`, while `hygienic-api` also imports and mounts `hygienic-web`. Cargo does not permit this package dependency cycle.

The implementation keeps the requested same-process Axum architecture without a cycle:
- `hygienic-web` owns Askama presentation types and templates and has no dependency on the API crate.
- `hygienic-api::web` owns HTTP route handlers and invokes existing API catalogue repositories/services.
- `hygienic-api::app` mounts the web router and API router into the same Axum process and shared state.
- No internal HTTP hop or duplicated catalogue query/business rules are introduced.

## Current implementation slice

The first web slice provides database-backed:
- Home page and domain discovery.
- Product discovery and search.
- Category listing.
- Product detail by vendor and product slug.
- Public product images from the existing public `product-media` bucket.

The cart, consultation, shop and help links currently render explicit connection-in-progress states; they are not represented as completed journeys. Authenticated forms, shopper checkout, consultation rooms, vendor/specialist/admin portals, agent management, HTMX fragments, CSRF/session hardening, asset fingerprinting and end-to-end coverage remain to be implemented in subsequent Part 5 commits.

## Invariants

- Product prices and availability come from existing catalogue DTOs and are formatted for display only.
- No browser calculation changes prices, totals or inventory.
- Restricted-category interstitials and authenticated workflows must be completed before Part 5 can be called complete.
- Payment state wording is centralized; pending payment must never be labelled paid or confirmed.
- Consultation text must never be placed in browser history, page metadata or data attributes.
- No deployment or production migration is part of Part 5.
