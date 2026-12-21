import {createServerClient} from "@supabase/ssr";
import {NextResponse,type NextRequest} from "next/server";

const SUPABASE_ORIGIN = "https://rdivhgghjmrgvbyqxlff.supabase.co";
const API_ORIGIN = "https://hygienic-marketplace.onrender.com";
const SUPABASE_WS_ORIGIN = "wss://rdivhgghjmrgvbyqxlff.supabase.co";

function requiresNonce(pathname:string):boolean{
 // Keep high-traffic public catalogue and marketing pages statically cacheable.
 // All other application routes receive a per-request nonce, including future
 // private routes, rather than depending on an ever-growing protected-route list.
 if(pathname==="/" || pathname==="/shop" || pathname==="/services" ||
    pathname==="/specialists" || pathname.startsWith("/discover") ||
    pathname.startsWith("/product/")) return false;
 return true;
}

function contentSecurityPolicy(nonce?:string):string{
 const scriptPolicy=nonce
  ? `script-src 'self' 'nonce-${nonce}' 'strict-dynamic'`
  : "script-src 'self' 'unsafe-inline'";
 const stylePolicy=nonce
  ? `style-src 'self' 'nonce-${nonce}' 'unsafe-inline'`
  : "style-src 'self' 'unsafe-inline'";
 return [
  "default-src 'self'",
  scriptPolicy,
  stylePolicy,
  "img-src 'self' data: blob: https://images.pexels.com "+SUPABASE_ORIGIN,
  "font-src 'self' data:",
  "connect-src 'self' "+SUPABASE_ORIGIN+" "+SUPABASE_WS_ORIGIN+" "+API_ORIGIN,
  "object-src 'none'",
  "base-uri 'self'",
  "form-action 'self'",
  "frame-ancestors 'none'",
  "manifest-src 'self'",
  "worker-src 'self' blob:",
  "upgrade-insecure-requests",
 ].join("; ");
}

export async function updateSession(request:NextRequest){
 const nonce=requiresNonce(request.nextUrl.pathname)
  ? Buffer.from(crypto.randomUUID()).toString("base64")
  : undefined;
 const csp=contentSecurityPolicy(nonce);
 const requestHeaders=new Headers(request.headers);
 if(nonce){
  requestHeaders.set("x-nonce",nonce);
  requestHeaders.set("Content-Security-Policy",csp);
 }
 let response=NextResponse.next({request:{headers:requestHeaders}});
 const url=process.env.NEXT_PUBLIC_SUPABASE_URL;
 const key=process.env.NEXT_PUBLIC_SUPABASE_PUBLISHABLE_KEY;
 if(url&&key){
  const supabase=createServerClient(url,key,{cookies:{
   getAll(){return request.cookies.getAll();},
   setAll(values,headers){
    values.forEach(({name,value})=>request.cookies.set(name,value));
    response=NextResponse.next({request:{headers:requestHeaders}});
    values.forEach(({name,value,options})=>response.cookies.set(name,value,options));
    Object.entries(headers??{}).forEach(([name,value])=>response.headers.set(name,value));
   }
  }});
  await supabase.auth.getClaims();
 }
 response.headers.set("Content-Security-Policy",csp);
 return response;
}
