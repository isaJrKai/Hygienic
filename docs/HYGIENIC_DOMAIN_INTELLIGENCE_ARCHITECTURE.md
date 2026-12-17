# Hygienic Domain Intelligence Architecture
## A niche commerce intelligence system built on Hygienic's own data model

**Status:** Architecture proposal for review; no production schema changes authorised.  
**Review date:** 17 December 2026.  
**Scope:** Product identity, vendor offers, safety evidence, discovery, privacy, inventory provenance, specialist boundaries and agentic commerce.  
**Relationship to Mudaala:** Reuses proven engineering principles and selected design patterns; does not share Mudaala's application, database, identity system, catalogue or infrastructure.

---

## 1. The decision

Hygienic should become a **domain-aware hygiene and care marketplace whose database makes the experience progressively more useful, accurate and safe**.

It should inherit the depth of engineering being pursued in Mudaala:

- one authoritative identity for a real-world product, with independent merchant offers;
- structured evidence instead of vague trust labels;
- a distinction between user intent and seller/product quality;
- auditable, explainable discovery decisions;
- event-driven workflows with idempotency and recoverable delivery;
- immutable commercial snapshots and explicit lifecycle transitions;
- bounded AI and agent permissions;
- simple user journeys over shared domain services.

But Hygienic must not copy Mudaala's general-commerce assumptions. Hygiene, personal care and specialist services have different product attributes, risks, confidentiality needs and evidence requirements.

**The database is an intelligence substrate, not an autonomous authority.** It holds facts, provenance, relationships, permissions, state transitions and evidence. Deterministic rules enforce safety and commercial truth. Models may help interpret or organise information, but cannot approve a regulated product, invent product efficacy, infer a diagnosis, authorise a professional, establish stock or settle a payment.

## 2. Product boundaries

1. Hygienic remains a separate application, repository, Supabase project, database, user identity boundary, storage namespace, credentials set and deployment.
2. A shopper should be able to discover ordinary public products without creating an account.
3. A product identity is not a seller offer. A seller offer is not proof of product authenticity.
4. Product safety, seller integrity, specialist credentials and fulfilment performance are different evidence domains. Do not collapse them into one trust score.
5. Category sensitivity, age scope, restricted status and regulatory requirements are eligibility controls, not ranking hints.
6. A saved item, opened product, consultation, enquiry, booking, order, payment and delivered order are different events.
7. Browsing or buying intimate and clinical products must not silently become a profile of a person's health, sex life, pregnancy, diagnosis or other sensitive circumstances.
8. Consultation content must never become general discovery, advertising, agent or merchant intelligence.
9. High-impact moderation, credential and safety decisions remain attributable to authorised human reviewers, with evidence and an appeal path.
10. Build incrementally. Preserve working records and APIs; prefer additive mappings and backfills over destructive rewrites.

## 2.1 Hygienic quality constitution — non-negotiable

Hygienic is a first-class hygiene and care marketplace. The standard is not "anything that can be listed". Every product, seller, professional service, transaction and customer interaction must meet a deliberately high bar for safety, authenticity, cleanliness, truthfulness, dignity and service quality.

**The premium promise is earned by control and consistency, not by price, expensive branding or visual polish.** An affordable product may qualify when it is authentic, safe for its intended use, correctly represented, lawfully marketable and properly handled. A famous or expensive brand does not receive an automatic pass.

The following are hard release and operating rules.

### Product admission

1. **No unknown product class.** Before publication, classify the item under the applicable product category and determine which legal, regulatory, labelling, registration, age, storage and professional controls apply in the markets where it is offered. Do not assume every hygiene product has the same regulator or approval pathway.
2. **No counterfeit, diverted, tampered, recalled, expired or knowingly misrepresented stock.** Any credible authenticity or safety concern triggers quarantine and review; it must not remain purchasable while a review is pending.
3. **No evidence-free claims.** Medical, therapeutic, antimicrobial, disinfectant, protective, hypoallergenic, dermatological, fertility, intimate-care or other material efficacy/safety claims require a source appropriate to the claim and category, followed by authorised review. AI-generated copy is not evidence.
4. **No invented product facts.** Manufacturer, brand, ingredients, active ingredients, formulation, strength, concentration, size, pack count, materials, instructions, warnings, origin, registration identifiers, batch and expiry must come from an appropriate source. Unknown stays unknown; it is never filled with a plausible guess.
5. **No false equivalence.** Products with different ingredients, formulation, concentration, intended use, material, size, fit, pack configuration or regulatory class are not interchangeable simply because their titles look similar.
6. **Category-specific completeness.** A product cannot be published until it has the mandatory facts defined for its category. Optional attributes may remain absent; safety-critical attributes may not.
7. **Authenticity evidence is distinct from vendor approval.** An approved vendor does not automatically make every item authentic. A genuine canonical product record does not prove that a particular vendor's stock is genuine.
8. **Product evidence has provenance and a lifecycle.** Store who asserted a fact, where it came from, who reviewed it, what was approved, when that evidence expires or must be refreshed, and how a correction or withdrawal is recorded.

### Seller and professional admission

1. Vendor identity, contact control, ownership, operating details and any category-specific authorisation must be checked proportionately before the vendor can publish in that category.
2. Where a product class requires a licence, registration, import/distribution authority or other permission, validate the relevant evidence and expiry. Do not apply a blanket "verified" badge to evidence that was never checked.
3. Specialists must have the credentials, current registration and clearly defined professional scope required for the service they advertise. A profile, certificate upload or self-declared title is not by itself proof of current authority to practise.
4. Evidence must have explicit states such as `not_submitted`, `submitted`, `under_review`, `verified`, `rejected`, `expired` and `revoked`. Only an authorised workflow may move it into or out of a verified state.
5. Review decisions must include the reviewer, time, reason, evidence reference and applicable policy/rule version. Material rejection or suspension needs a correction or appeal path except for immediate protective quarantine.

### Stock, storage and fulfilment

1. **Traceability where required.** Where the product class needs batch/lot or serial traceability, it must be recorded at receipt and tied to the exact vendor variant and stock movement. A single batch field on a product variant must not stand in for multiple lots.
2. **Expiry and recall are operational controls.** Expired, recalled, damaged, contaminated, tampered, quarantined or otherwise ineligible stock must not be reserved, quoted, sold or dispatched. Apply earliest-expiry-first allocation for categories where expiry is relevant.
3. **Storage and transport conditions must be category-aware.** If a product requires temperature, moisture, light, cleanliness or handling controls, the seller and fulfilment workflow must capture and enforce those conditions. Do not claim a controlled cold chain or hygienic handling unless it is evidenced.
4. **Packaging and customer privacy matter.** Packaging must protect product integrity and preserve discretion where the category requires it. Delivery communications must not unnecessarily reveal sensitive product details.
5. **Returns and complaints must preserve safety.** Intake, resale eligibility, seal integrity, tampering, contamination and disposal rules must be category-specific. Never return a product to sellable stock merely because a return was received.
6. **Recall readiness is mandatory.** The platform must be able to identify affected vendor offers, lots, orders and recipients; suspend affected stock; record the action; and support an authorised customer notification without exposing sensitive buyer information.

### Customer experience and integrity

1. Product pages must distinguish manufacturer/canonical facts from the vendor's offer, evidence status, price, availability and fulfilment terms.
2. A "verified", "approved", "authentic", "tested", "clinical", "safe" or similar label may only appear when its exact meaning, evidence and issuing authority are defined. Do not use vague badges.
3. Show exact matches and alternatives honestly. Explain material differences; never call an alternative equivalent without evidence and appropriate authority.
4. Provide accurate instructions and warnings from approved sources where relevant. The interface must not turn product listings into diagnosis or treatment advice.
5. The marketplace must make reporting, correction, complaints, returns and recall communication reachable. Repeated quality failures affect eligibility before they affect ranking.
6. Do not use ratings or testimonials as proof of efficacy, safety, authenticity or professional competence. Review eligibility and moderation must be evidence-based and protect customer privacy.

### Quality gates are enforced, not decorative

- Publication is blocked when mandatory category facts or required evidence are missing, expired, rejected or under review.
- Checkout/quote and stock reservation re-check current eligibility; a product that was eligible yesterday may be blocked today.
- Picking/dispatch re-checks lot, expiry, recall, quarantine and handling state where relevant.
- High-impact exceptions require an authorised human and an immutable reasoned audit record.
- AI may extract candidate facts, detect inconsistencies, summarise evidence or route a case for review. It cannot approve products, validate a licence, establish authenticity, decide medical suitability or override a hard gate.
- A failed verification, policy, recall or inventory-integrity dependency fails closed for the affected item. It must not quietly fall back to "approved".

**Release rule:** no customer-facing launch is acceptable while a mandatory product-safety, seller-verification, traceability, privacy, complaint, recall or fulfilment control is represented only by a mock, a frontend label, a manual promise or an unconnected API.

---

## 3. Verified current foundation

The repository and the connected production database were inspected on 17 December 2026.

### Production database observations

- Supabase project: Hygienic, region `eu-west-2`, PostgreSQL 17, status `ACTIVE_HEALTHY`.
- The database records 38 applied migrations, latest `20261208190144_part5_lock_down_public_app_tables`.
- The live application schema contains 50 tables/views.
- The production taxonomy contains 18 hygiene domains and 25 categories.
- At inspection time there were no vendor, product, product-variant, specialist or booking rows, and no pending outbox rows.
- The production catalogue therefore has taxonomy foundations but no merchant supply history from which to infer real discovery or conversion quality.

These are point-in-time counts, not promises about future production state. Re-run the same read-only checks before any data migration.

### Existing domain design

Hygienic already has important niche foundations:

- `hygiene_domains` and `categories` with sensitivity, age scope, product/consultation eligibility, restricted status and regulatory flags.
- Vendor-owned `products`, with names, brand, ingredients, usage notes, JSONB attributes, publication status and a generated search vector.
- Vendor-owned `product_variants`, with seller SKU, label, price, stock, reserved quantity, barcode, batch number and expiry date.
- Vendor-owned product images with object-key ownership constraints.
- Immutable inventory movements.
- Orders, order-item snapshots, payments, provider observations, quotes, ledger entries, deliveries and payouts.
- An audit log, transactional outbox, dead-letter queue, notification queue and idempotency keys.
- Scoped, revocable AI agents with explicit actions, spending limits and human-confirmation boundaries.
- Specialist profiles, credentials, professional scope, services, availability, bookings, encrypted consultation messages and outcomes.
- Separate private storage for vendor documents and consultation attachments.

The current product model is vendor-centred: `products.vendor_id` is required, and a product variant must belong to the same vendor as its product. This is a useful seller-ownership model, but it does not yet give multiple vendors a shared authoritative identity for the same real-world product.

### Important gaps to solve deliberately

1. There is no marketplace-wide canonical product/variant catalogue.
2. Category-specific attributes live in an open JSONB object rather than a versioned typed attribute contract.
3. A product's commercial variant currently carries a single batch number and expiry date. That cannot represent multiple independent batches of the same variant cleanly.
4. Product facts and marketing/health claims do not yet have a complete source-and-review evidence lifecycle.
5. The database does not yet have the Mudaala-style distinction between buyer preference evidence, product/offer evidence and an explainable discovery decision record.
6. Operational outbox and audit records exist, but their event contracts must be reviewed before analytical consumers are allowed to use them.
7. The live catalogue has no merchant data yet, so relevance, fulfilment and repeat-purchase models cannot be calibrated from production behaviour.

Do not interpret these gaps as a reason to replace the existing schema. The existing order, inventory, booking, payment, ledger, consultation and security domains remain authoritative.

## 4. Product identity and vendor offers

This is the first major structural adaptation of the Mudaala work.

### 4.1 Separate three different things

| Concept | Meaning | Proposed authority |
|---|---|---|
| Canonical product | The manufacturer-defined or carefully reviewed real-world product identity | New global catalogue product |
| Canonical variant | The exact sellable formulation, size, material, concentration or pack configuration | New global catalogue variant |
| Vendor offer | A particular vendor's commercial offer, stock, location, images, SKU and terms | Existing `app.products` and `app.product_variants` initially |

A global product can have multiple canonical variants. A canonical variant can have offers from multiple vendors. Each vendor's offer remains independent.

For the first migration stage, do not create a second parallel vendor-offer table merely to rename an existing concept. Keep the current vendor-owned product and variant records as the seller-facing offer records and add nullable references to canonical catalogue identities after their invariants are proven.

### 4.2 Identity must be category-aware

A title-only match is unsafe. Two products with similar names may differ in formulation, strength, material, intended use, size or pack configuration.

An identity signature should use the fields that define sameness for that category. Depending on the category, those may include:

- manufacturer or brand and a verified product code/GTIN;
- domain and taxonomy leaf;
- product form and intended use;
- ingredients or active ingredient set, where relevant;
- concentration or strength, where relevant;
- material, dimensions or fit, where relevant;
- net quantity, pack count and selling unit;
- model or manufacturer SKU;
- category-specific structured attributes.

Price, seller, seller description, seller SKU, stock, batch, expiry, location, delivery coverage, photos, availability and engagement are offer or inventory facts. They must not be part of canonical product identity.

A batch or expiry date identifies a stock lot, not a new product. A new formulation, concentration, size or pack definition may be a distinct canonical variant.

### 4.3 Matching policy

- Prefer verified manufacturer identifiers where available.
- Otherwise use an exact, deterministic, category-specific structured signature.
- Normalise case, whitespace and known units without changing meaning.
- Treat missing values as unknown, not as proof that two products are identical.
- Keep different formulations, active ingredients, concentrations, sizes, pack counts and regulated classes separate.
- Do not merge on title similarity, embeddings or LLM judgement.
- AI may propose a possible match for a reviewer; it cannot create a trusted canonical link.
- Unbranded or generic products may receive a provisional identity with an explicit source/confidence state. They must not inherit manufacturer evidence they do not have.

The goal is precision before recall. A duplicate that remains separate can be reviewed later; an incorrect merge can mislead a buyer about what they are purchasing.

### 4.4 Browse and product-page behaviour

For a canonical product, the shopper should be able to see the real offers available from different vendors, and compare current price, exact variant, availability freshness, delivery or collection coverage, seller evidence and fulfilment information.

Do not hide distinct offers merely because they refer to the same canonical product. Conversely, do not present a vendor's duplicate data-entry rows as independent products when they are genuinely the same offer.

A canonical product page must never imply that every seller's stock, price, photos, returns policy or authenticity evidence is shared. Those facts belong to the relevant vendor offer.

### 4.5 Safe additive migration

The eventual migration should:

1. Create canonical product and variant tables in the private `app` schema.
2. Add nullable canonical references to current vendor-owned product/variant rows.
3. Backfill only unambiguous exact matches.
4. Keep unmatched, unbranded and incomplete records independent.
5. Use database-side constraints/triggers or one reviewed domain service so all creation paths apply the same identity contract.
6. Apply RLS, grants, restricted Data API exposure and cross-vendor isolation tests before any runtime reads.
7. Preserve every existing product, variant, image, inventory movement, order-item snapshot, quote, payment, enquiry and audit record.
8. Provide a rollback path that disables new catalogue reads without deleting canonical identities or seller data.

No production migration is authorised by this document.

## 5. Typed product facts, safety and provenance

Hygienic needs a stronger product grammar than a general marketplace because product comparability can depend on formulation, concentration, materials, fit, pack size, use, warnings and age restrictions.

Introduce a versioned category-attribute contract before building broad recommendation logic.

Each attribute definition should establish:

- stable key and category/taxonomy scope;
- data type and allowed values;
- unit and conversion rules where applicable;
- whether it is searchable or filterable;
- sensitivity classification;
- whether it is public, vendor-private or reviewer-only;
- whether a source or review is required;
- validation rules and schema version.

Keep current JSONB attributes as a compatibility source while typed definitions are introduced. Do not silently reinterpret legacy keys or units.

### Product assertions and evidence

Distinguish a product fact from a claim about the product.

Examples of facts include a printed pack size or manufacturer identifier. Claims such as “treats”, “prevents”, “clinically proven”, “hypoallergenic” or “safe for everyone” require an appropriate source and review; they must not be generated by marketing copy or AI.

A future evidence record should capture the subject, fact/claim type, asserted value, source type, source reference, reviewer, decision, validity period and correction/withdrawal history. Sensitive documents should remain in private storage; the public catalogue should expose only approved facts and safe references.

Regulatory approval, age gating and restricted-category decisions remain deterministic and human-governed. A model can extract a label for review; it cannot approve it.

## 6. Inventory, batches and product integrity

The existing `inventory_movements` ledger is a good foundation. Preserve its append-only nature.

For categories that require traceability, introduce a separate inventory-lot layer rather than treating one batch and one expiry date as attributes of the whole variant.

A lot may need:

- vendor and vendor-variant ownership;
- batch/lot identifier;
- received quantity and remaining quantity;
- manufacture and expiry dates where supplied;
- supplier/source evidence;
- quarantine, recall, damage and expiry state;
- receipt and movement references.

Enforce that a lot belongs to the same vendor and variant as its stock movements. Where expiry control is required, allocate using earliest-expiry-first logic and prevent expired, recalled or quarantined stock from being reserved or sold.

Do not require batch tracking for every ordinary product where it adds no safety value. The category contract determines the required controls.

Product authenticity and stock availability are separate facts. A genuine product can be out of stock; an available product can be counterfeit or unverified.

## 7. Discovery intelligence: three separate evaluations

Mudaala's useful distinction between buyer affinity and merchant/product quality should become three independent Hygienic evaluations.

### A. Current need and shopper-controlled preferences

Understand the current request: product/domain, exact variant, size or formulation, budget, quantity, preferred brand, delivery area, collection preference and any explicit constraints.

Use the current request first. A shopper should receive useful results without an account or historical profile.

Do not infer a health condition, pregnancy, menstrual status, sexual activity, diagnosis, disability, age beyond the necessary eligibility check, or other sensitive circumstance from search terms, product views, saves, purchases or consultation activity.

Persistent personalisation should be opt-in and limited to explicit, shopper-controlled preferences. For intimate, clinical and minor-sensitive domains, do not create a behavioural affinity profile by default. A user's private save or purchase is not permission to use that fact for unrelated recommendations, advertising or merchant targeting.

Allow users to inspect, correct, reset and disable any stored preference. If a preference itself could reveal sensitive information, apply a stricter storage and access policy or keep it only within the user-initiated request.

### B. Product suitability and safety eligibility

Evaluate whether the product actually matches the request and whether the product facts support showing it.

Hard gates come before ranking:
- category is active and permits products;
- age scope and required age checks are satisfied;
- restricted and regulatory review requirements are satisfied;
- product and variant are active and not recalled/quarantined;
- material product facts are sufficiently complete for that category;
- no unsupported therapeutic or safety claim is presented as verified.

A similar item is not automatically an equivalent substitute. Show exact matches separately from alternatives. Never let AI invent clinical equivalence or recommend a medication, clinical device or treatment substitute without an approved professional workflow.

### C. Vendor and offer serviceability

Evaluate the specific offer, not just the vendor:
- vendor approval and identity evidence;
- product-to-vendor authority and authenticity evidence;
- exact variant, price and selling unit;
- stock and reservation correctness;
- last-confirmed availability;
- lot/expiry eligibility where relevant;
- delivery/collection serviceability and realistic lead time;
- response and fulfilment evidence from genuine transactions;
- disputes, returns and verified customer outcomes.

A good vendor does not make every product safe or relevant. A good product does not make every vendor reliable.

### Ranking contract

Apply hard eligibility first, then contextual matching, then an explainable and bounded ordering. Keep paid placement separate and label it if ever introduced. Do not allow commercial spend or popularity to bypass safety, authenticity or relevance.

Use simple fallbacks when preference or intelligence services are absent: deterministic search, exact category filters, clear alternatives and honest availability states.

## 8. Privacy-safe measurement and decision evidence

Mudaala's anonymous discovery-decision ledger is a useful evaluation pattern, but Hygienic needs a stricter policy because the catalogue itself can reveal sensitive interests.

Keep these events distinct:

| Event | What it proves | What it does not prove |
|---|---|---|
| Search | A request was made | A health state or lasting preference |
| Product impression | A card was visibly presented | Interest or suitability |
| Product open | A detail page was opened | Purchase intent |
| Save | A shopper privately saved an item | Consent to notify a seller |
| Enquiry | A shopper intentionally contacted a seller | A sale |
| Quote | Terms were calculated and frozen | Payment |
| Payment settlement | Provider/buyer evidence met the settlement contract | Successful delivery |
| Delivery | Delivery workflow recorded completion | Product satisfaction |
| Buyer-confirmed outcome | A buyer reported a defined outcome | Universal product efficacy |

### Decision evidence rules

- Never persist raw search text, exact coordinates, phone numbers, session/device identifiers or consultation content in discovery analytics.
- Do not link a discovery decision to a buyer identity.
- For standard, non-sensitive categories, bounded anonymous decision evidence may be evaluated after privacy review, with coarse request context, a fixed retention period, and no raw query text.
- For intimate, clinical or minor-sensitive categories, do not persist per-request candidate/product snapshots or a decision record that could reveal the exact product sought. Use only suitably aggregated, thresholded operational counts or no analytics where safe aggregation cannot be demonstrated.
- Do not let analytics readers join private consultation, booking-reason, outcome or product-suggestion records to buyer discovery behaviour.
- Treat saves and private lists as private by default. They must not create vendor alerts, enquiries or public social proof.
- Record impression only after a real visibility threshold; record opens separately. Neither is a ranking reward by itself.

The ledger is for evaluation and accountability, not an automatic ranking input. A decision record documents what the system selected; it does not prove the shopper saw it, trusted it or bought it.

## 9. Specialist and consultation boundary

The specialist marketplace is a separate professional-service domain, not another product category.

Keep separate:
- professional identity and credential evidence;
- registration, licence expiry and permitted scope;
- approved categories and services;
- availability and booking lifecycle;
- private consultation messages and attachments;
- encrypted consultation outcomes;
- reviews tied to completed eligible bookings.

Never use consultation reasons, message content, encrypted outcomes or their linked product suggestions to build general buyer affinity, target advertising, rank vendors or train a general product recommender.

Public specialist discovery may use approved professional facts, permitted scope, language and published availability. It must not expose private booking details.

AI may assist navigation and explain published product information. It must not diagnose, prescribe, determine clinical urgency or replace a qualified specialist. Any product suggestion emerging from a consultation remains within the authorised consultation record and must be disclosed appropriately; it must not become a marketplace endorsement.

## 10. Event-driven operations and commercial truth

Build on the current transactional outbox, idempotency keys, audit log, immutable inventory movement ledger and worker role.

A future domain-event contract should identify event type, schema version, aggregate, occurrence time, actor class, request correlation and permitted payload fields. Example operational events:

- `catalogue.product.reviewed`
- `catalogue.variant.matched`
- `offer.price.changed`
- `offer.availability.confirmed`
- `inventory.lot.received`
- `inventory.lot.quarantined`
- `inventory.lot.expired`
- `order.placed`
- `payment.settled`
- `order.delivered`
- `order.returned`
- `specialist.credential.reviewed`
- `booking.completed`
- `product.claim.reviewed`
- `product.recalled`

These are examples, not permission to add a large event table immediately. Define payload allowlists and privacy classifications before consumers are implemented. A worker must not receive plaintext consultation content merely because it consumes the same outbox.

Commercial invariants remain deterministic:
- UGX integer money;
- quotes freeze price, stock and fees;
- orders preserve product/variant/price snapshots;
- idempotency prevents duplicate state-changing requests;
- provider observations do not themselves settle payments;
- only verified settlement and authorised finance transitions post ledger entries;
- state changes follow explicit role-aware transitions;
- every operational consumer is retryable, bounded and observable.

## 11. Agentic commerce boundaries

Hygienic's agent foundation should become useful without gaining access to the wrong data.

Default agent scope should be public catalogue read. Additional cart, quote, order or booking permissions must be explicit, narrow, revocable, expiring and auditable.

Agents must never:
- read consultation messages, reasons, attachments or encrypted outcomes;
- read private buyer preference history or infer sensitive states;
- bypass category age, restricted-product, regulatory or vendor-approval gates;
- assert product equivalence or efficacy without approved evidence;
- alter seller identity, price, stock, ledger or credential decisions outside an authorised workflow;
- move money beyond the user's explicitly authorised per-order and daily limits.

A human confirmation should remain required by default for financial commitment. An agent's explanation is not a substitute for the database's eligibility and permission checks.

## 12. Implementation sequence and release gates

### Phase 0 — Baseline and contracts

- Re-read all production migrations and compare them with `pg_catalog`, not only repository files.
- Re-run counts, RLS, grants, indexes, triggers and function-security checks.
- Define category-specific identity keys and typed attributes with representative hygiene products.
- Threat-model sensitive-category analytics and specialist-data separation.
- Preserve the current production behaviour.

**Exit:** written product/variant identity contract, validated attribute dictionary, category quality gates, evidence-state contract, and a verified migration baseline.

### Phase 1 — Canonical catalogue foundation

- Add canonical product and canonical variant tables in an isolated migration.
- Add nullable references to the current vendor-owned product and variant records.
- Backfill only provably exact matches.
- Add deterministic identity enforcement and reviewer-controlled correction.
- Add cross-vendor RLS and no-direct-public-write tests.

**Exit:** a vendor's exact variant maps to one canonical variant without merging seller offers or commercial history; incomplete or unverified products remain unpublished.

### Phase 2 — Offer and inventory integrity

- Map existing vendor products/variants to canonical identities.
- Add lot tracking only for categories that need it.
- Add provenance and product-claim evidence workflows.
- Make product detail pages compare real offers without confusing product facts and seller facts.

**Exit:** price, stock, batch, expiry, authenticity and delivery remain correctly attributed to each vendor; expired, recalled, quarantined or mishandled stock cannot be sold.

### Phase 3 — Explainable discovery

- Build deterministic exact-variant and category-aware matching.
- Show the reason a product is eligible and distinguish exact matches from alternatives.
- Add anonymous measurement only for categories that pass the privacy review.
- Keep sensitive-category decision data aggregate-only or disabled.
- Evaluate relevance, exposure fairness, availability freshness, fulfilment and cost.

**Exit:** repeatable offline tests and a bounded staging experiment demonstrate better discovery without privacy or safety regression.

### Phase 4 — Merchant and specialist operating depth

- Connect seller catalogue maintenance, stock/lot handling, order fulfilment, returns and product corrections.
- Connect specialist credential renewal, service scope, availability, booking and verified outcomes.
- Give administrators evidence queues, review reasons, appeals and immutable decisions.

**Exit:** complete end-to-end shopper, vendor, specialist and admin journeys with tenant-isolation, quality-gate, complaint, recall and abuse tests.

### Phase 5 — Bounded agents and continuous improvement

- Expose only approved read models and workflow actions to agents.
- Use the event/outbox system for operational feedback, not unrestricted personal data collection.
- Introduce opt-in standard-domain preferences only where evidence shows meaningful user benefit.
- Keep kill switches, cost limits, deterministic fallbacks and audit trails.

**Exit:** agents cannot bypass policy or inspect private health/consultation data; discovery remains useful when every AI provider is unavailable.

## 13. What we explicitly do not copy from Mudaala

- A general-purpose product taxonomy or merchant model.
- Persistent behavioural affinity for intimate, clinical or minor-sensitive shopping.
- A single buyer persona or opaque trust score.
- Unbounded behavioural history, raw-query logging or per-person impression tracking.
- A canonical product match based only on title or fuzzy AI similarity.
- General commerce assumptions that ignore formulation, strength, material, batch, expiry, regulatory status or professional scope.
- Mudaala's deployment, database, user accounts, secrets, storage or payment configuration.

## 14. Review sources and implementation status

Patterns reviewed from Mudaala on 17 December 2026:

- Product constitution and platform operating principles: outcome-first work, evidence before confidence, separate buyer relevance from merchant quality, and privacy-respecting measurement.
- [PR #591 — buyer affinity and shop niches](https://github.com/isaJrKai/mudaala-cloudflare/pull/591): sparse, taxonomy-scoped signals, immutable save-time evidence, bounded ranking, exact opt-ins and explicit non-use of unsupported outcomes.
- [PR #593 — canonical product identity](https://github.com/isaJrKai/mudaala-cloudflare/pull/593): conservative identity matching while keeping merchant offers and histories independent.
- [PR #595 — anonymous discovery decision ledger](https://github.com/isaJrKai/mudaala-cloudflare/pull/595): reconstructable server decisions, allowlisted context, separate impressions/opens and bounded retention.

Those three pull requests were open and not merged/deployed at the time of review. They are design and implementation evidence, not proof of production capability. Hygienic should independently test the patterns against its own domain and privacy model.

**The quality constitution in Section 2.1 is a non-negotiable product standard for all future implementation and release decisions.**\n\n**This document is an architecture decision proposal, not a migration specification.** Before authorising DDL, verify the exact production catalogue, role grants, RLS policies, function security, migration history and application call paths. No production tables were changed during this review.
