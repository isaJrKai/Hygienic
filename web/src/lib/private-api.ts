import "server-only";
import {createHmac} from "node:crypto";
import {isIP} from "node:net";
import {headers} from "next/headers";
import {createClient} from "@/lib/supabase/server";
const BASE=(process.env.HYG_API_BASE_URL||"https://hygienic-marketplace.onrender.com").replace(/\/$/,"");
const API_TIMEOUT_MS=4_000;

async function signedClientIpHeaders():Promise<Record<string,string>>{
 const key=process.env.HYG_PROXY_SIGNING_KEY;
 if(!key)return {};
 try{
  const incoming=await headers();
  const raw=incoming.get("x-real-ip")??incoming.get("x-forwarded-for")?.split(",")[0];
  const ip=raw?.trim();
  if(!ip||isIP(ip)===0)return {};
  const timestamp=String(Math.floor(Date.now()/1000));
  const signature=createHmac("sha256",key).update(`hygienic:proxy-ip:v1:${ip}:${timestamp}`).digest("base64url");
  return {
   "x-hygienic-client-ip":ip,
   "x-hygienic-client-timestamp":timestamp,
   "x-hygienic-client-signature":signature,
  };
 }catch{
  // Static generation and build-time catalogue reads have no incoming visitor.
  return {};
 }
}

export async function privateApi<T>(path:string):Promise<T|null>{
 const supabase=await createClient();
 const {data:claims}=await supabase.auth.getClaims();
 if(!claims?.claims)return null;
 const {data:session}=await supabase.auth.getSession();
 const token=session.session?.access_token;
 if(!token)return null;
 try{
  const response=await fetch(BASE+path,{
   headers:{
    authorization:"Bearer "+token,
    accept:"application/json",
    ...await signedClientIpHeaders(),
   },
   cache:"no-store",
   signal:AbortSignal.timeout(API_TIMEOUT_MS),
  });
  if(!response.ok)return null;
  const body=await response.json() as {data:T};
  return body.data??null;
 }catch{return null;}
}
