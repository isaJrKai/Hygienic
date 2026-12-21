"use client";

import {useState} from "react";
import Link from "next/link";
import {useSearchParams} from "next/navigation";
import {ArrowRight,Mail,ShieldCheck} from "lucide-react";
import {createClient} from "@/lib/supabase/client";
import {Button} from "@/components/ui/button";
import {WasherMark} from "@/components/washer-mark";

const PRODUCTION_SITE_URL="https://hygienic-web.vercel.app";

function getSafeNextPath(next:string|null,siteUrl:string){
 if(!next||!next.startsWith("/")||next.startsWith("//"))return "/account";
 try{
  const destination=new URL(next,siteUrl);
  if(destination.origin===new URL(siteUrl).origin){
   return destination.pathname+destination.search+destination.hash;
  }
 }catch{/* Fall through to the account page. */}
 return "/account";
}

function getAuthRedirectUrl(next:string|null){
 const configuredSiteUrl=process.env.NEXT_PUBLIC_SITE_URL?.trim();
 const siteUrl=configuredSiteUrl?.startsWith("https://")
  ? configuredSiteUrl.replace(/\/+$/, "")
  : PRODUCTION_SITE_URL;
 const redirect=new URL("/auth/callback",siteUrl);
 redirect.searchParams.set("next",getSafeNextPath(next,siteUrl));
 return redirect.toString();
}

export function AuthForm(){
 const params=useSearchParams();
 const [email,setEmail]=useState("");
 const [step,setStep]=useState<"email"|"sent">("email");
 const [busy,setBusy]=useState(false);
 const [notice,setNotice]=useState("");
 const [error,setError]=useState(params.get("error")==="auth_callback"?"That sign-in link could not ¶»§q«^