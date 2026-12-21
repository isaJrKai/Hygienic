# Service Provider Foundation

## Purpose

Hygienic uses one service-provider domain for individual practitioners and service organisations. A provider can publish multiple locations and offerings. Offerings can represent appointments, classes or community activities. This is not a replacement for the commerce-vendor domain: commerce vendors continue to own product inventory and orders.

## Domain vocabulary

- **Service provider:** public identity and approval boundary for an individual or organisation.
- **Membership:** a user's active, suspended or removed relationship to a provider.
- **Location:** a public service venue with its own contact details, address and timezone.
- **Offering:** a reusable description of a bookable or discoverable service, including kind, delivery mode, duration, UGX price, booking requirement, optional capacity and publication status.
- **Legacy specialist service:** an existing `app.consult_services` row mirrored into the shared offering catalogue by `source_consult_service_id`.

## Membership authority

| Membership | Manage provider profile | Manage locations and offerings | Manage membership |
|---|---:|---:|---:|
| Owner | Yes | Yes | Yes |
| Administrator | Yes | Yes | Yes |
| Manager | Yes | Yes | No |
| Staff | No | No | No |

An active manager can maintain a linked specialist's public profile fields, but specialist verification, clinical scope and payout fields remain administrator-controlled. Ownership transfers and owner-membership changes require an administrator.

## Publication and privacy rules

- New providers start in `pending_review`.
- Only administrators or the system can approve, suspend, reject or close a provider.
- Offerings start as `draft`.
- The database rejects publishing an offering unless its provider is approved and not deleted.
- Public reads are limited to approved providers, active locations and published offerings.
- Provider membership is checked in PostgreSQL RLS, not only in API handlers.
- Existing specialist profile and consultation records keep their IDs; they are linked rather than recreated.
- The legacy consultation tables remain authoritative for existing appointment, payment and message workflows. Mirrored service offerings cannot be independently edited through the generic offering API.

## API surface

| Method | Route | Purpose |
|---|---|---|
| POST | `/v1/service-providers` | Create an individual or organisation provider |
| GET | `/v1/me/service-providers` | List active provider memberships for the caller |
| GET | `/v1/service-providers/by-slug/{slug}` | Read an approved public provider profile |
| PATCH | `/v1/service-providers/{provider_id}` | Update public provider profile fields |
| POST | `/v1/service-providers/{provider_id}/locations` | Add a service location |
| POST | `/v1/service-providers/{provider_id}/offerings` | Create an offering in draft state |
| PATCH | `/v1/service-offerings/{offering_id}` | Update a provider-owned non-legacy offering |

All responses use the standard API `{ "data": ... }` envelope. Management endpoints require authenticated user context. Public provider profile reads do not require sign-in.

## What this slice does not implement

The foundation intentionally does not yet ship:

- Provider onboarding or management screens.
- Team invitation delivery, acceptance or staff permission UI.
- Provider moderation and approval screens.
- Scheduled occurrences for classes or community activities.
- Seat inventory, group reservations, cancellation release or waitlists.
- Customer favourites, shareable recommendations or family delegation.
- New appointment booking or payment flows for generic service offerings.
- SMS/WhatsApp reminder delivery.

These are separate domain slices. In particular, an offering's optional `capacity` value is descriptive metadata only; actual group participation requires occurrence-level capacity and reservation records.

## Next engineering increments

1. Provider onboarding and owner workbench using the shared API.
2. Admin provider review and verification.
3. Provider team membership invitation and role-management flows.
4. General appointments reusing provider identity and location, while retaining the specialist booking workflow until parity is tested.
5. Class/activity occurrences, seat inventory and waitlists.
