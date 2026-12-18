# Hygienic Domain Intelligence Architecture
## A consumer hygiene, health-information and wellbeing ecosystem built on Hygienic's own data model

**Status:** Architecture proposal for review; no production schema changes authorised.  
**Review date:** 18 December 2026.  
**Scope:** Marketplace, knowledge and publishing, specialist services, wellbeing activities, personal continuity, trust, privacy, commerce and domain intelligence.  
**Relationship to Mudaala:** Reuses proven engineering principles and selected design patterns; does not share Mudaala's application, database, identity system, catalogue or infrastructure.

---

## 1. The decision

Hygienic should become a **consumer hygiene, health-information and wellbeing ecosystem** whose shared identity, domain services and intelligence make everyday participation useful, connected and safe. Commerce is a foundational experience, not the entire product.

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

Hygienic is a consumer hygiene, health-information and wellbeing ecosystem. Its promise is to make useful participation easy while applying proportionate safeguards where a product, service, claim or interaction creates a meaningful risk.

**The premium promise is earned by care, clarity, reliability and dignity — not by price, expensive branding, excessive onboarding or visual polish.** Affordable products and informal small sellers should be able to participate when the applicable requirements are met. A famous or expensive brand does not receive an automatic pass.

The following principles govern the platform. They are not a universal checklist that every seller or contributor must complete before participating. Requirements are selected by product class, service type, professional scope, jurisdiction and risk.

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

- Ask only for the information needed for the selected product class and seller activity. Do not make unrelated credentials or documents prerequisites for ordinary low-risk listings.
- Publication is blocked only when a requirement that actually applies to that category is missing, expired, rejected or under review.
- Checkout/quote and stock reservation re-check applicable eligibility; picking/dispatch re-check lot, expiry, recall, quarantine and handling state where relevant.
- High-impact exceptions require an authorised human and an auditable reason. Low-risk cases should use clear self-service correction rather than manual queues.
- AI may extract candidate facts, detect inconsistencies, summarise evidence or route a case for review. It cannot approve a regulated product, validate a licence, establish authenticity, decide medical suitability or override a hard gate.
- A failed verification, policy, recall or inventory-integrity dependency blocks only the affected product, offer, service or action. It must not quietly fall back to "approved", and must not unnecessarily disable unrelated seller activity.

**Release rule:** no customer-facing launch is acceptable while a mandatory product-safety, seller-verification, traceability, privacy, complaint, recall or fulfilment control is represented only by a mock, a frontend label, a manual promise or an unconnected API.

---


## 2.2 The product is an ecosystem, not a catalogue

Hygienic should be designed around the reasons people return to it, not only around the transaction they complete. Commerce is essential, but it is one of several connected experiences.

The platform has five first-class experience domains:

1. **Marketplace:** discover, compare, buy and sell hygiene, personal-care and eligible wellbeing products.
2. **Knowledge and publishing:** read, write, save, discuss and share useful educational material from qualified professionals and credible contributors.
3. **Specialist services:** discover professionals, understand their scope, enquire, book and attend private services where supported.
4. **Wellbeing activities and programmes:** discover and participate in activities such as yoga, movement, guided routines, coaching, workshops, habit programmes and group sessions.
5. **Personal experience and relationships:** follow creators or specialists, manage interests, save useful material, control reminders and receive relevant updates.

These experiences should feel like one coherent application, not five disconnected mini-apps. A person's identity and preferences can connect their experience, but permissions and private data remain bounded by domain.

The platform must not equate "keeping people around" with maximising screen time. Healthy retention comes from usefulness, continuity, trust, relationships and user-chosen routines. No dark patterns, manufactured urgency, shame-based health messaging, compulsive streaks or notification pressure.

### Consumer journeys to support

- A shopper finds a product, buys it, later reads a related educational article and chooses to follow its author.
- A reader discovers a reproductive-health article, saves it and follows the verified professional who wrote it.
- A person discovers a yoga coach, views the coach's public programme and voluntarily joins a class or routine.
- A member receives a reminder they explicitly opted into for a scheduled class or coaching check-in.
- A person privately seeks a mental-health specialist and communicates through a confidential service workflow without that activity appearing in public feeds or advertising.
- A small seller joins, lists permitted everyday products and grows without needing to become a clinic, registered company or professional practice unless the law or category actually requires it.

### One platform, separate capability boundaries

A yoga coach may publish general movement education and offer non-clinical coaching without being represented as a doctor. A licensed physiotherapist offering clinical treatment is a different service and needs the relevant professional controls. A doctor publishing general education is not automatically providing a consultation. A private mental-health consultation is not a public discussion thread.

The product model must express these distinctions instead of using a generic "expert" role for everyone.

## 2.3 Knowledge, publishing and creator intelligence

The knowledge layer should support articles and other educational formats as a first-class publishing system.

Content types may include:
- educational articles and explainers;
- short tips and structured guides;
- audio and video lessons;
- professional Q&A or moderated discussions;
- programmes, class descriptions and workshop material;
- references and reading lists.

A content record should distinguish author, contributor role, topic, format, publication state, intended audience, sources, review state, revision history and any relevant disclosures. It should support drafts, previews, edits, publication, correction, withdrawal and appeals.

### Contributor identity and review

Do not force every contributor through the same professional verification process.

- General community contributors may publish within ordinary community rules.
- Wellness coaches may describe non-clinical services and credentials truthfully.
- Regulated professionals must have the applicable identity and current credential/scope checks before being presented as verified professionals or offering regulated services.
- A professional's credential status should be displayed with precise meaning and date/context, not a generic platform endorsement.
- Editorial review should be proportional to the content's claims and potential harm.

### Content integrity

Use a graduated moderation model:
- ordinary low-risk educational content: community standards, reporting and sampled review;
- health claims, product efficacy claims or advice that could materially affect care decisions: source requirements and appropriately qualified review;
- dangerous instructions, fraudulent credentials, harmful misinformation or imminent-risk content: prompt restriction and escalation.

Do not suppress responsible discussion merely because it mentions menstruation, reproductive health, mental health or intimate care. The platform should be welcoming and respectful. It should intervene based on the actual content and risk, not topic stigma.

Ratings and reactions should measure reader usefulness or experience, not certify medical accuracy. Keep distinct:
- content usefulness feedback;
- author reputation and verified professional status;
- clinical evidence and editorial review;
- service reviews tied to completed bookings.

A popular article is not necessarily accurate. A highly rated coach is not automatically clinically qualified.

## 2.4 Specialist, coach and activity intelligence

The platform should model several provider types explicitly rather than treating every provider as a clinician.

Potential provider/service classes:
- regulated healthcare professional;
- mental-health professional;
- reproductive-health professional or educator;
- allied health professional;
- non-clinical wellbeing coach;
- yoga, movement or fitness instructor;
- workshop, class or programme organiser;
- other approved education or wellbeing contributor.

Each provider profile should state what they offer, who it is for, delivery format, location or online availability, languages, pricing where applicable, qualifications or experience, scope limitations and how a person can participate.

### Service and activity lifecycle

A class, coaching programme, workshop, educational event and private consultation are not the same object. Model their differences explicitly.

A common service lifecycle may include draft, published, scheduled, booking/open, full, completed, cancelled and archived states, with service-specific transitions. Participation may be free, paid, invitation-based or open without booking.

For recurring routines and coaching:
- users choose whether to follow, enrol or receive reminders;
- coaches can publish schedules and materials within their permitted scope;
- reminders are opt-in, configurable and easy to stop;
- progress tracking is private by default;
- no health outcome or adherence claim is inferred from attendance;
- no coach receives sensitive health or purchase history merely because a user follows them.

### Clinical and non-clinical boundary

A non-clinical yoga coach can guide a general movement routine, but must not diagnose an injury or prescribe treatment outside their qualifications. A mental-health professional's private service requires stricter credential, confidentiality and safeguarding controls than a public wellbeing article. The platform should route risk to the appropriate workflow and must not pretend that a general coach is a clinician.

## 2.5 Personalisation, continuity and healthy retention

Personalisation should be useful, explainable and user-controlled.

Potential signals, subject to consent and privacy classification:
- topics a person explicitly follows;
- creators or specialists they choose to follow;
- programmes or classes they enrol in;
- content they save;
- reminder settings they configure;
- public categories and non-sensitive product preferences they explicitly select.

Do not silently convert sensitive product browsing, purchases, consultation activity, mental-health interests or reproductive-health reading into a persistent health profile. Do not use private consultation or booking data to target products, creators or advertisements.

The home experience can combine:
- relevant new articles from followed contributors;
- upcoming classes or programmes the person joined;
- opted-in coaching reminders;
- useful updates from followed specialists;
- product discovery based on the current need and explicit preferences;
- editorial collections and broadly useful education.

Keep the feed understandable. Explain why something appears when useful. Provide controls to unfollow, mute, dismiss, reset or disable personalisation. Do not make a user follow a professional to access ordinary product information or essential health guidance.

Notifications must be event- and preference-driven, not engagement-driven. Separate transactional updates (booking changes, order status) from optional content notifications. Set sensible frequency limits, quiet hours, category controls and one-step unsubscribe. Never put sensitive product names, consultation details or mental-health information in lock-screen previews by default.

## 2.6 Trust as a shared service, not a participation wall

Trust and safety should support all experience domains through reusable primitives:
- identity and contact verification;
- role and scope declarations;
- evidence records with provenance and expiry;
- category/service-specific rules;
- content reports and moderation decisions;
- complaints, appeals and corrections;
- privacy classifications and access logs;
- incident response and recall workflows.

The same primitive can support different levels of assurance. For example, contact verification may be sufficient for an ordinary seller account, while a regulated service requires current professional registration and scope review.

Do not require all sellers, coaches, writers and clinicians to submit the same documents. Ask for evidence at the point where it becomes relevant, explain why it is needed, save progress, and let people participate in other permitted areas while one category or service is under review.

## 2.7 Intelligence architecture: shared foundation, bounded domain engines

The intelligence layer should be a set of cooperating domain engines, not one giant AI assistant or one opaque user score.

- **Catalogue intelligence:** category taxonomy, canonical identity, attributes, offers, availability and comparability.
- **Safety and evidence intelligence:** applicable rules, claims, provenance, credentials, recalls and review states.
- **Discovery intelligence:** current need, product eligibility, offer serviceability and explainable ordering.
- **Knowledge intelligence:** topics, content formats, sources, editorial states, moderation and reader usefulness.
- **Provider intelligence:** professional or coach type, scope, services, schedules, programmes and participation.
- **Continuity intelligence:** followed topics/providers, enrolments, saved content and user-controlled reminders.
- **Trust and operations intelligence:** complaints, abuse reports, appeals, incidents, audit, outbox and operational health.
- **Measurement intelligence:** privacy-safe aggregates that distinguish exposure, engagement, booking, purchase and completed outcomes.

AI can assist search understanding, content organisation, accessibility, translation, summarisation and reviewer triage. It must not silently invent health facts, certify a professional, diagnose a person, prescribe treatment, determine product suitability in place of required controls, or make irreversible high-impact moderation decisions.

Start with deterministic rules and straightforward user controls. Add models only where they demonstrably improve a real workflow, and preserve useful fallbacks when AI providers are unavailable.

## 2.8 What "easy to participate in" means operationally

- A low-risk seller can create an account and publish an eligible listing with a short, guided flow.
- Category-specific questions appear only when relevant to the selected product.
- A person can publish ordinary educational content without pretending to be a licensed professional.
- A professional can submit credentials once, see their review state and understand what remains outstanding.
- A coach can publish a non-clinical class or programme without being forced into a clinical workflow.
- A person can browse public content and products without an account where privacy and law permit.
- Rejections explain the exact issue and how to correct it.
- A restriction on one product or service does not automatically suspend unrelated legitimate activity.
- No user is pressured to disclose a diagnosis or intimate personal detail to use ordinary marketplace features.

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

The sequence is intentionally experience-led. Hygienic already has a large commerce and consultation foundation; the first priority is not to add another marketplace engine. Close the security/scope gaps, then build the missing knowledge and wellbeing experiences using the infrastructure that exists.

### Phase 0 — Protect the current foundation

- Confirm the production Supabase Data API exposed-schema configuration and test the actual anonymous REST surface.
- Remove direct anonymous exposure to private vendor, specialist and internal moderation columns while preserving intentionally public profile and catalogue DTOs.
- Add regression tests for anonymous, authenticated, vendor, specialist and administrator access.
- Enforce the provider's approved service/category scope and current credential validity at public discovery and booking.
- Test/fix duplicate appointment-slot generation when a date-specific availability window overlaps a recurring rule.
- Choose and document the canonical customer-facing web surface so new domains are not implemented twice.

**Exit:** Public data exposure is verified against the real production API, provider scope rules are tested, and existing shopper/seller/specialist journeys remain intact.

### Phase 1 — Knowledge and publishing

- Introduce a small publishing domain for articles, explainers, guides and later audio/video.
- Support ordinary contributors and professional contributors without forcing everyone through the same credential workflow.
- Connect published professional authors to their existing specialist profile when appropriate; do not create a second identity.
- Support drafts, previews, editing history, publication, correction, withdrawal, references/source links, topics and reports.
- Keep editorial review proportional to the claim and potential harm.
- Add a separate “useful” or reader-feedback signal; do not reuse product-purchase reviews or consultation reviews and do not present popularity as medical validation.

**Exit:** A contributor can publish an ordinary low-risk article; a verified professional can publish within their accurately described scope; readers can report and give usefulness feedback; corrections and moderation are auditable.

### Phase 2 — Provider and coach capability model

- Preserve the specialist profile, credentials, services and private consultation domain.
- Extend provider capabilities deliberately for non-clinical wellbeing coaches, yoga instructors, educators and activity organisers.
- Do not force a yoga teacher through clinical registration checks unless the offered service actually crosses into regulated clinical practice.
- Keep professional registration, permitted clinical scope, education credentials and non-clinical experience as distinct claims.
- Permit one account to participate as a shopper, seller, author, specialist or coach through relationships/capabilities, rather than continually expanding a single account-role enumeration.

**Exit:** A coach can truthfully describe and offer a non-clinical activity, while clinical services remain tied to applicable and current professional scope.

### Phase 3 — Activities, classes and programmes

- Introduce activity/session and programme concepts for yoga classes, workshops, group learning and coaching routines.
- Support online/in-person format, host, schedule, capacity, enrolment, cancellation and participation/attendance as appropriate.
- Keep group enrolment separate from private clinical bookings; do not repurpose encrypted consultation bookings as a generic events table.
- Let coaches share routine materials and offer voluntary check-ins without obtaining a participant's private shopping or consultation history.
- Add payments only where the activity needs them and reuse the existing money/ledger patterns instead of duplicating financial infrastructure.

**Exit:** A person can discover an activity, understand who hosts it, join or book it, receive relevant updates and manage their participation.

### Phase 4 — Continuity and user-controlled relationships

- Add topic/creator follows, saved content and activity/programme subscriptions only where they provide clear value.
- Build the home/feed from explicit relationships and chosen activity first; do not begin with opaque behavioural profiling.
- Extend the existing notification/outbox system for class reminders, followed-author updates and opted-in coaching check-ins.
- Give users controls for frequency, quiet hours, channel, mute/unfollow, pause and unsubscribe.
- Keep intimate, reproductive, mental-health and consultation activity out of ad targeting and inferred health profiles.

**Exit:** Returning users see useful updates from things they intentionally follow or join, and can easily control or stop those updates.

### Phase 5 — Evidence-led commerce deepening

- Revisit canonical product and variant identity when multi-vendor supply creates a real duplicate/comparison problem.
- Add typed category attributes and product-claim evidence incrementally, beginning with categories where product differences or claims materially affect safe selection.
- Add separate lot tracking only for categories and fulfilment models that require traceability.
- Improve discovery only after genuine supply and outcome data exist; start with deterministic matching and transparent filters.
- Keep agent capabilities on approved public information and already-authorised user actions.

**Exit:** Commerce improvements solve observed catalogue and fulfilment problems without adding unnecessary seller friction or using sensitive personal behaviour.

### Cross-phase release rule

No phase is complete because tables, endpoints or screens exist. Verify complete user journeys, tenant isolation, data minimisation, clear error states, accessible controls, operational recovery and truthful product/service presentation. A control should block only the product, service or action to which it applies; it should not unnecessarily disable a person's other legitimate participation.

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

**Sections 2.1–2.8 form the product and domain intelligence constitution.** Their purpose is proportionate safeguards and useful participation, not a universal compliance wall. Every future implementation must identify the user benefit, the applicable risk, the minimum necessary evidence, the responsible decision-maker and the privacy boundary before adding a new gate or data field.\n\n**This document is an architecture decision proposal, not a migration specification.** Before authorising DDL, verify the exact production catalogue, role grants, RLS policies, function security, migration history and application call paths. No production tables were changed during this review.


## 15. Domain-to-database audit — 18 December 2026

This section records a read-only comparison of the repository, the live Supabase schema/migration history, key Rust handlers, the Next.js routes and the Axum/Askama server-rendered routes. It is a point-in-time audit, not a statement that every listed flow has been production-journey tested.

### 15.1 Production baseline observed

- Supabase project is healthy on PostgreSQL 17.12 in `eu-west-2`.
- The live database has 38 recorded migrations; the latest is `20261208190144_part5_lock_down_public_app_tables`.
- The `app` schema has 50 relations (tables and views), with 18 hygiene domains and 25 categories.
- At the time of this audit, production contained one profile and zero vendors, vendor memberships, products, variants, specialists, specialist-category mappings, consultation services, availability rules/exceptions, bookings, consultation messages/reviews, notifications, outbox events or dead-letter events.
- These are point-in-time counts. They mean there is currently no meaningful production seller/provider/booking history from which to calibrate ranking, retention or recommendation models. Start with clear deterministic discovery, not a purportedly intelligent recommender trained on nonexistent activity.

### 15.2 Domain coverage map

| Experience domain | What already exists | What is missing or only partial | Direction |
|---|---|---|---|
| Marketplace | Profiles, vendors, vendor memberships, taxonomy, products, variants, images, carts, quotes, checkout, orders, stock movements, payments, deliveries, payouts and buyer reviews. | No global canonical product/variant identity; attributes are open JSONB; no full claim/evidence lifecycle; one batch/expiry pair on a variant cannot model multiple stock lots; no complete recall-to-order/recipient workflow. | Preserve all existing commerce records. Add canonical identity, typed facts and lot traceability only when actual catalogue/supply requirements justify them. |
| Seller participation | Vendor registration, owner/manager/stock/order-handler membership, product drafts, stock and order operations, seller dashboards, vendor moderation. | Current database trigger requires an approved vendor to publish any active product. Vendor-created active status is converted to pending review; manual approval is required. This is a uniform review gate today, not yet a risk-tiered seller experience. | Keep low-risk onboarding lightweight. Ask category-specific questions only when the seller selects a category that needs them. A review of one restricted item should not block unrelated ordinary listings. |
| Product integrity | Category sensitivity, age scope, product/consultation eligibility, restricted flag and coarse regulatory flag; approved-vendor check; admin product moderation; stock movement history. | Regulatory flag is a category hint, not product approval or evidence. No structured claim-source-review history or independent authenticity record per vendor offer. | Define a compact category rules contract and use evidence only for material claims or product classes that require it. Do not turn ordinary listing into a document-collection exercise. |
| Specialists and private services | Specialist profiles, a fixed list of professional/educator types, one set of credential/document fields, service listings, weekly availability, date exceptions, private bookings, encrypted consultation reasons/messages/outcomes, booking reviews, audited administrator access. | No yoga/wellbeing coach type or class/programme lifecycle. Credential fields have no separate document/version lifecycle. Registration expiry is stored but is not checked in the current public specialist search or booking path. `specialist_categories` exists but the inspected API path does not apply it to search/booking scope. | Preserve the existing clinical consultation boundary. Introduce provider capabilities by service type; enforce current credential and approved scope for regulated services only. |
| Knowledge and publishing | Existing account identity, specialist public profiles, object storage, audit and moderation primitives can be reused. | No article/post/content model, authoring endpoint, drafts/revisions, source references, topics/tags, content reports, reader bookmarks/follows or content-usefulness feedback. Existing product reviews require delivered purchases; consultation reviews require completed bookings. Neither is an article rating system. | Create a distinct, small publishing domain. Let ordinary contributors publish ordinary content; connect verified professional authorship where relevant. Moderate claims and risk, not the mere mention of intimate or reproductive topics. |
| Wellbeing activities | Existing public profiles, services, availability patterns, notifications and outbox can inform the design. | Current `consult_services` and `bookings` model time-bounded one-to-one consultations with private reasons, status and financial settlement. No group class, workshop, programme, enrolment, attendance, coach routine or activity subscription model exists. | Build separate activity/session/programme participation concepts. Do not reuse clinical consultation bookings for group activities. |
| Continuity and relationships | Profiles, saved cart state, existing notification queue, outbox and SMS/WhatsApp opt-in preferences. | No follow graph, followed topics/creators, article bookmarks, activity enrolments or structured content notification preferences. Current channel preferences are only SMS/WhatsApp booleans; no quiet-hours, content frequency or per-topic controls were observed. | Reuse notifications/outbox. Add only user-chosen follows, saves and reminder preferences; make mute, pause and opt-out easy. |
| Trust and operations | RLS, separate `hygienic_app`/`hygienic_worker` roles, audit log, sensitive-access log, idempotency, outbox/dead letters, payment/payout observations, worker code, admin moderation APIs and an Axum/Askama admin queue. | The Next.js App Router has no corresponding admin pages. Two web presentation surfaces now coexist: Next.js shopper/seller/specialist pages and Axum/Askama server-rendered pages including admin and legacy flows. | Reuse the operating foundation. Choose one canonical customer-facing surface and explicitly designate the other as admin/compatibility or retire it after route-by-route verification. |
| Agents | Scoped/revocable agent records, token hashes, catalogue read view, bounded spend and human-confirmation controls. | No publishing, creator or activity actions are defined, and no need has yet been proven for them. | Keep agents out of private clinical data and do not extend their scope until a concrete user workflow justifies it. |

### 15.3 Specialist scope is a real correctness gap

The current specialist design is a good starting point, but its controls are not yet fully joined:

1. Public specialist search filters by approved status, specialist type and consultation mode. It does not check whether a registration has expired.
2. The inspected booking service checks that the specialist is approved and that the chosen category allows consultation. It does not establish that the specialist is approved for that particular category through `specialist_categories`.
3. The `specialist_categories` table exists, but no inspected Rust search/booking call path or database function was found using it.
4. The supported specialist-type constraint does not include yoga instructors or general non-clinical wellbeing coaches.
5. The current availability generator uses `UNION ALL` for recurring availability and date-specific available exceptions; overlapping windows may therefore generate duplicate candidate slots unless tested and normalised.

These are targeted scope/scheduling fixes, not a reason to subject every educator or coach to clinical licensing. A non-clinical yoga class needs an honest provider description and activity rules; a regulated clinical service needs the applicable professional scope and current credential checks.

### 15.4 Publishing and activity boundaries

Do not create a generic social-media system just to add articles. The first knowledge domain can remain deliberately small: author, content format, title/body or media reference, topics, source links, publication/revision state, report/moderation state and reader usefulness feedback. Connect a professional author's public profile when appropriate; avoid a separate identity and avoid requiring credentials for every low-risk contribution.

Likewise, a yoga class, recurring routine or workshop is not a private consultation. Activity participation needs its own lifecycle (publish, schedule, join/enrol, capacity, cancellation, attendance/completion and optional reminders). A one-to-one clinical booking keeps its encrypted reason, messages and outcome privacy. Coach check-ins must be opt-in and must not give coaches access to a participant's medical or purchase history.

Reader ratings should mean “useful to me” or “my experience with this content”. They must not be presented as proof that a treatment works, that a product is safe or that an author is clinically qualified. Keep article feedback, product purchase reviews and completed-consultation reviews separate.

### 15.5 Important Data API exposure check

The live database currently grants `anon` (and `authenticated`) schema usage and table-level `SELECT` on `app.vendors`, `app.specialists` and `app.products`. Their RLS policies restrict which rows are visible, but table-level `SELECT` does not hide individual columns.

The read-only privilege check found anonymous column access to fields that should not be part of public profiles, including vendor ownership/payout/document references; specialist user IDs, registration identifiers/expiry and credential document references; and product moderation notes/internal fields. The repository's `supabase/config.toml` includes `app` in its local Data API schema list. However, the live PostgREST exposed-schema setting was not independently confirmed in this audit, and no anonymous HTTP read of these fields was performed. There are also currently no vendor, product or specialist rows in production.

This is therefore a **high-priority potential exposure path, not a confirmed data exfiltration incident**. Before enabling populated public profiles or expanding the Data API surface:
- verify the actual production exposed-schema configuration;
- test the production anonymous REST boundary with a controlled synthetic record;
- revoke broad anonymous access to private columns/tables or expose only explicit public projections/views;
- keep private documents in private storage and preserve public product/profile pages through approved API DTOs or safe views;
- add regression tests that prove private fields remain unreadable to `anon` and unrelated authenticated users.

The Supabase security advisor also returned a warning that leaked-password protection is disabled. Treat this as an independent Auth hardening setting to review; it does not explain or negate the column-grant finding.

### 15.6 Presentation and participation model

The repository has a Next.js App Router surface for home, discovery, product detail, shopper account, seller portal and specialist discovery/application/dashboard. It does not currently have consumer knowledge, articles, activity/programme or follow/feed pages. The Rust/Axum Askama surface also contains home/discovery, seller and specialist pages plus admin queues and sensitive-access workflows. The presence of both surfaces should be an explicit architecture decision, not an accidental invitation to implement every new domain twice.

The current `profiles.role` is a single role value, while shop membership and specialist identity are modelled through related records. Do not add a static account role for every possible activity such as author, yoga coach, educator or programme host. A person may be a shopper, seller, author and coach at the same time. Model participation as the relevant provider/contributor capability and relationship, with the minimum permissions required for each action.

### 15.7 Audit conclusion

Hygienic does **not** need a wholesale database rebuild. It already has substantial commerce, payments, vendor, private consultation, audit and worker foundations. The genuine new product capability is knowledge publishing and wellbeing activity participation, supported by user-controlled continuity. The most urgent pre-expansion work is verifying the public Data API boundary and joining specialist credentials/scope to discovery and booking.

Do not add canonical catalog tables, a new notification engine, a general AI recommender, a broad social graph or a second identity model simply because the ecosystem has grown. Build the smallest coherent version of each missing experience, reuse the existing transactional and security foundations, and only deepen the data model when a real user journey demonstrates the need.

**Audit scope:** read-only. No production DDL, records, permissions, API routes or deployments were changed during this audit.
