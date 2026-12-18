# Hygienic UI and UX review

**Review date:** 18 December 2026  
**Scope:** Repository-level review of the Next.js storefront and role workspaces, plus the Axum/Askama administration surface.

## Product surfaces

Hygienic currently has two presentation layers:

- **Next.js App Router (Vercel):** shopper discovery, product detail, cart and checkout, customer account and addresses, seller workspace, specialist directory/application and specialist workspace.
- **Axum/Askama (Render API service):** the administration dashboard and review queues, restricted consultation-content access, and older server-rendered marketplace, seller and specialist routes.

The Next.js App Router has no Admin route. The Admin space is therefore not part of the Vercel storefront UI today. This is an architectural fact, not just a styling issue. This pass improves the existing secured Admin workflows rather than creating a second, partial Admin implementation in Next.js.

## Findings

### Shopper experience
The Next.js storefront already has a deliberate Hygienic identity, responsive navigation, product cards, product detail, cart and a staged checkout. A consumer shopping journey should remain editorial and calm; it should not acquire operational KPI panels or an enterprise-dashboard aesthetic.

The priority is to keep browsing focused, make product facts and seller offer facts distinct, and make decisions legible. Form labels, constraints and feedback should sit close to the relevant fields.

### Seller experience
The seller portal already supports business overview, catalogue, stock adjustment, order fulfilment and payout settings. The routes did not have persistent role-specific navigation, so navigation depended on page-specific breadcrumbs and calls to action.

A persistent seller workspace rail now connects the four existing areas and shows the active section. It reuses existing routes and adds no new backend action.

### Specialist experience
The specialist dashboard already exposes appointment counts, availability, services, consultation schedule and profile status. Those tasks were presented as a long single page without persistent section navigation.

The workspace rail now anchors to the existing availability, service and appointment sections. These are navigation affordances to existing capabilities, not claims of new specialist features.

### Admin and operations
The Admin space was the least mature visual surface. It inherited the public marketplace header/footer, used a horizontal row of links, simple metric tiles and generic stacked review forms. The visual hierarchy did not clearly distinguish everyday moderation from restricted consultation access.

The refreshed Admin shell provides:
- a dedicated operations rail for the existing queues;
- a review overview using the four real pending-queue counts;
- clearer record identity, status, submission time and record-reference hierarchy;
- separate clinical-scope assignment and moderation-decision panels;
- decision labels that say what action is being recorded;
- a separate restricted-access surface for consultation content.

Only fields already present in the current server view models are displayed. The interface does not invent applicant emails, uploaded evidence, risk scores, performance metrics, charts, recent activity or queue counts.

## Design direction and references

Hygienic should feel like a carefully operated care and commerce service, not a generic component-library demo and not a Dribbble concept copied into a live application.

- **Cohesion:** GitHub Primer explains the value of consistent navigation, shared patterns and a unified component language. https://primer.github.io/design/
- **Purposeful actions:** button text should explain the action; variants communicate hierarchy. Keyboard focus should remain visible. https://primer.github.io/brand/components/Button/
- **Merchant workflows:** Shopify Polaris guidance recommends focused object-specific forms, good spacing and progressive disclosure instead of overwhelming operators with long forms. https://shopify.dev/docs/apps/design/user-experience/forms and https://shopify.dev/docs/apps/design/visual-design
- **Operational data:** Carbon's data-table guidance supports sortable columns, row expansion and bulk actions when the workflow and data support them. Hygienic's current queue API does not provide search, filtering, sorting, pagination or bulk actions, so this pass deliberately does not draw inert versions of those controls. https://www.carbondesignsystem.com/building-blocks/core/components/data-table/guidelines
- **Accessibility:** preserve native form semantics, high-contrast focus indicators and practical pointer targets. WCAG 2.2 Success Criterion 2.5.8 defines a 24-by-24 CSS-pixel minimum target size subject to stated exceptions. https://www.w3.org/TR/wcag/
- **Visual exploration:** Dribbble concepts can help explore layout density, information hierarchy and admin composition, but are not evidence of working product behaviour. https://dribbble.com/shots/26251310-Modern-eCommerce-Dashboard-UI-Admin-Panel-Product-Management

Dribbble is used only for visual reference. No demo metrics, charts, static-template controls or copied imagery are introduced.

## Remaining product-level gaps

This pass improves the structure and presentation of existing backed capabilities. It does not make the wider Hygienic ecosystem feature-complete.

- A Next.js Admin surface, or an explicit long-term choice to keep Axum/Askama as the Admin surface, remains an architecture decision.
- Duplicate legacy customer/seller/specialist routes still need route-by-route disposition.
- Knowledge publishing, classes/programmes and user-controlled continuity described in the domain architecture are still separate product and engineering work.
- Advanced queue search, sorting, pagination, bulk operations and expanded evidence review require server/API support before they can be surfaced.
- Full authenticated desktop/tablet/mobile visual QA requires access to live role accounts and a browser session; this repository pass does not claim to have performed that live QA.

The guiding standard is premium through clarity, restraint, accessibility and reliable interaction—not decorative complexity.
