import {createHmac} from "node:crypto";
import {isIP} from "node:net";
import {NextRequest,NextResponse} from "next/server";
import {createClient} from "@/lib/supabase/server";
export const dynamic="force-dynamic";
const API_BASE=(process.env.HYG_API_BASE_URL||"https://hygienic-marketplace.onrender.com").replace(/\/$/,"");
const UPSTREAM_TIMEOUT_MS=12_000;
const ALLOWED=["v1/me/service-providers","v1/me/service-appointments","v1/service-providers/","v1/catalogue/", "v1/delivery-zones", "v1/addresses","v1/products/","v1/cart","v1/cart/","v1/quotes","v1/quotes/","v1/checkout","v1/orders","v1/orders/","v1/specialists","v1/specialists/","v1/services","v1/service-offerings/","v1/service-appointments","v1/bookings","v1/bookings/","v1/vendors/register","v1/vendor","v1/vendor/"];

function addSignedClientIp(request:NextRequest,headers:Headers):void{
 const key=process.env.HYG_PROXY_SIGNING_KEY;
 if(!key)return;
 const raw=request.headers.get("x-real-ip")
  ?? request.headers.get("x-forwarded-for")?.split(",")[0]?.trim();
 const ip=raw?.trim();
 if(!ip||isIP(ip)===0)return;
 const timestamp=String(Math.floor(Date.now()/1000));
 const signature=createHmac("sha256",key).update(`hygienic:proxy-ip:v1:${ip}:${timestamp}`).digest("base64url");
 headers.set("x-hygienic-client-ip",ip);
 headers.set("x-hygienic-client-timestamp",timestamp);
 headers.set("x-hygienic-client-signature",signature);
}

async function forward(request:NextRequest,context:{params:Promise<{path:string[]}>}){
 const {path}=await context.params;const joined=path.join("/");
 if(!ALLOWED.some(prefix=>joined===prefix.replace(/\/$/,"")||joined.startsWith(prefix)))return NextResponse.json({error:{code:"not_found",message:"This route is not available."}},{status:404});
 if(!["GET","POST","PUT","PATCH","DELETE"].includes(request.method))return NextResponse.json({error:{code:"method_not_allowed",message:"This method is not supported."}},{status:405});
 const incoming=new URL(request.url);const headers=new Headers({accept:"application/json"});const contentType=request.headers.get("content-type");if(contentType)headers.set("content-type",contentType);
 addSignedClientIp(request,headers);
 const idempotency=request.headers.get("idempotency-key");if(idempotency&&/^[a-zA-Z0-9._:-]{8,128}$/.test(idempotency))headers.set("idempotency-key",idempotency);
 const vendorId=request.headers.get("x-hygienic-vendor-id");if(vendorId&&/^[0-9a-f-]{36}$/i.test(vendorId))headers.set("x-hygienic-vendor-id",vendorId);
 try{const supabase=await createClient();const {data:claims}=await supabase.auth.getClaims();if(claims?.claims){const {data:session}=await supabase.auth.getSession();if(session.session?.access_token)headers.set("authorization","Bearer "+session.session.access_token);}}catch{/* Public requests remain public; the Rust API still enforces private access. */}
 const body=["GET","HEAD"].includes(request.method)?undefined:await request.arrayBuffer();
 try{const upstream=await fetch(API_BASE+"/"+joined+incoming.search,{method:request.method,headers,body,cache:"no-store",redirect:"manual",signal:AbortSignal.timeout(UPSTREAM_TIMEOUT_MS)});const out=new NextResponse(await upstream.arrayBuffer(),{status:upstream.status});const type=upstream.headers.get("content-type");if(type)out.headers.set("content-type",type);out.headers.set("cache-control","private, no-store");return out;}
 catch{return NextResponse.json({error:{code:"upstream_unavailable",message:"The Hygienic service is temporarily unavailable. Please try again."}},{status:503});}
}
export const GET=forward;export const POST=forward;export const PUT=forward;export const PATCH=forward;export const DELETE=forward;
