import "server-only";
import {createHmac} from "node:crypto";
import {isIP} from "node:net";
import {headers} from "next/headers";
const API_BASE=(process.env.HYG_API_BASE_URL||"https://hygienic-marketplace.onrender.com").replace(/\/$/,"");
// Public catalogue reads use a short shared cache so discovery can keep serving
// the last successful snapshot while the API wakes after inactivity.
// Member-specific reads remain in private-api.ts and are deliberately never cached.
const API_TIMEOUT_MS=2_500;
const API_REVALIDATE_SECONDS=60;

async function signedClientIpHeaders():Promise<Record<string,string>>{
 const key=process.env.HYG_PROXY_SIGNING_KEY;
 // Build-time static generation has no visitor identity. Runtime requests do.
 if(!key||process.env.NEXT_PHASE==="phase-production-build")return {};
 try{
  const incoming=await headers();
  const raw=incoming.get("x-real-ip")??incoming.get("x-forwarded-for")?.split(",")[0];
  const ip=raw?.trim();
  if(!ip||isIP(ip)===0)return {};
  const timestamp=String(Math.floor(Date.now()/1000));
  const signature=createHmac("sha256",key).update(`${ip}:${timestamp}`).digest("base64url");
  return {
   "x-hygienic-client-ip":ip,
   "x-hygienic-client-timestamp":timestamp,
   "x-hygienic-client-signature":signature,
  };
 }catch{
  // Cached/static generation paths do not always have an incoming request.
  return {};
 }
}

export type Domain={id:string;slug:string;name:string;icon?:string|null;blurb?:string|null};
export type Category={id:string;domain_id:string;slug:string;name:string;sensitivity:string;age_scope:string;allows_consultation:boolean;restricted:boolean};
export type ProductCardData={product_id:string;variant_id:string;product_slug:string;name:string;brand?:string|null;vendor_name:string;vendor_slug:string;category_slug:string;price_ugx:number;compare_at_ugx?:number|null;available_qty:number;image_key?:string|null};
export type ProductDetail={product_id:string;vendor_id:string;vendor_slug:string;vendor_name:string;category_slug:string;domain_slug:string;sensitivity:string;age_scope:string;slug:string;name:string;brand?:string|null;description?:string|null;ingredients?:string|null;usage_notes?:string|null;attributes:Record<string,unknown>;variants:{id:string;sku:string;label:string;price_ugx:number;compare_at_ugx?:number|null;available_qty:number;is_active:boolean}[];images:{object_key:string;alt_text:string;width_px:number;height_px:number}[]};
export type Specialist={id:string;slug:string;display_name:string;specialist_type:string;scope_flag:string;headline?:string|null;languages:string[];average_rating:number};
async function api<T>(path:string):Promise<T|null>{
  try{
    const signed=await signedClientIpHeaders();
    const response=await fetch(API_BASE+path,{
      next:{revalidate:API_REVALIDATE_SECONDS},
      headers:{accept:"application/json",...signed},
      signal:AbortSignal.timeout(API_TIMEOUT_MS)
    });
    if(!response.ok)return null;
    const body=(await response.json()) as {data:T};
    return body.data??null;
  }catch{return null;}
}
export async function getDomains():Promise<Domain[]>{return (await api<Domain[]>("/v1/catalogue/domains"))??[];}
export async function getCategories(domain?:string):Promise<Category[]>{const q=domain?"?domain_slug="+encodeURIComponent(domain):"";return (await api<Category[]>("/v1/catalogue/categories"+q))??[];}
export async function searchProducts(input:{q?:string;category?:string;domain?:string;limit?:number;offset?:number}={}):Promise<ProductCardData[]>{
 const q=new URLSearchParams();if(input.q)q.set("q",input.q);if(input.category)q.set("category",input.category);if(input.domain)q.set("domain",input.domain);q.set("limit",String(input.limit??24));q.set("offset",String(input.offset??0));
 const result=await api<{items:ProductCardData[];limit:number;offset:number}>("/v1/catalogue/search?"+q.toString());return result?.items??[];
}
export async function getProduct(id:string):Promise<ProductDetail|null>{return api<ProductDetail>("/v1/products/"+encodeURIComponent(id));}
export async function getSpecialists():Promise<Specialist[]>{return (await api<Specialist[]>("/v1/specialists?limit=12"))??[];}

export type PublicService={id:string;title:string;mode:string;duration_min:number;price_ugx:number;is_free:boolean;description?:string|null};
export async function getSpecialistServices(specialistId:string):Promise<PublicService[]>{
 return (await api<PublicService[]>("/v1/specialists/"+encodeURIComponent(specialistId)+"/services"))??[];
}

export type ServiceOffering={
  id:string;
  provider_id:string;
  provider_slug:string;
  provider_name:string;
  provider_kind:string;
  offering_slug:string;
  title:string;
  offering_kind:string;
  summary?:string|null;
  description?:string|null;
  delivery_mode:string;
  duration_minutes:number;
  price_ugx:number;
  is_free:boolean;
  requires_booking:boolean;
  booking_confirmation_mode:string;
  location_id:string;
  location_name:string;
  address_line:string;
  area?:string|null;
  district:string;
  timezone:string;
};
export async function getServiceOfferings(input:{q?:string;area?:string;limit?:number;offset?:number}={}):Promise<ServiceOffering[]>{
 const q=new URLSearchParams();
 if(input.q?.trim())q.set("q",input.q.trim());
 if(input.area?.trim())q.set("area",input.area.trim());
 q.set("limit",String(input.limit??24));
 q.set("offset",String(input.offset??0));
 return (await api<ServiceOffering[]>("/v1/services?"+q.toString()))??[];
}
export async function getServiceOffering(id:string):Promise<ServiceOffering|null>{
 return api<ServiceOffering>("/v1/service-offerings/"+encodeURIComponent(id));
}
