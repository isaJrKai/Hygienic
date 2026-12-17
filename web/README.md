# Hygienic Web

Customer-facing Hygienic marketplace built with Next.js App Router, React and TypeScript. Rust/Axum remains the system of record for catalogue, inventory, quotes, checkout, orders, vendor operations, specialists and authorization. This app is a presentation/session layer and does not connect directly to PostgreSQL.

## Local development
1. Copy .env.example to .env.local.
2. Run npm install.
3. Run npm run dev and open http://localhost:3000.

The public catalogue intentionally displays real API data only. No mock products, fake prices, stock counts or demo vendors are inserted into production.

## Environment
Set NEXT_PUBLIC_SUPABASE_URL and NEXT_PUBLIC_SUPABASE_PUBLISHABLE_KEY to the Hygienic project values. Set HYG_API_BASE_URL to the Rust API origin. Never expose DATABASE_URL, a Supabase service-role/secret key, OTP pepper, payment credentials or content-encryption keys in this app.

## Main routes
/ marketplace home · /discover product discovery · /product/[id] product detail · /specialists specialist discovery · /cart shopper basket · /sign-in email OTP · /account order history · /shop partner entry.