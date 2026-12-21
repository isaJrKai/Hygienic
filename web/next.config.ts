import type { NextConfig } from "next";
const nextConfig: NextConfig = {
  poweredByHeader: false,
  reactStrictMode: true,
  compress: true,
  images: { remotePatterns: [{ protocol: "https", hostname: "rdivhgghjmrgvbyqxlff.supabase.co" }] },
  async headers() {
    const staticPublicCsp = "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob: https://images.pexels.com https://rdivhgghjmrgvbyqxlff.supabase.co; font-src 'self' data:; connect-src 'self' https://rdivhgghjmrgvbyqxlff.supabase.co wss://rdivhgghjmrgvbyqxlff.supabase.co https://hygienic-marketplace.onrender.com; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'; manifest-src 'self'; worker-src 'self' blob:; upgrade-insecure-requests";
    return [
      { source: "/", headers: [{ key: "Content-Security-Policy", value: staticPublicCsp }] },
      { source: "/specialists", headers: [{ key: "Content-Security-Policy", value: staticPublicCsp }] },
      { source: "/:path*", headers: [
      { key: "X-Content-Type-Options", value: "nosniff" },
      { key: "Referrer-Policy", value: "strict-origin-when-cross-origin" },
      { key: "X-Frame-Options", value: "DENY" },
      { key: "Strict-Transport-Security", value: "max-age=31536000" },
      { key: "Permissions-Policy", value: "camera=(), microphone=(), geolocation=()" }
    ] },
    ];
  }
};
export default nextConfig;