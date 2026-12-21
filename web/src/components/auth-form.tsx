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
 const [error,setError]=useState(
  params.get("error")==="auth_callback"
   ? "That sign-in link could not be completed. Please request a fresh link."
   : ""
 );

 async function requestLink(event:React.FormEvent<HTMLFormElement>){
  event.preventDefault();
  setBusy(true);setError("");setNotice("");
  try{
   const supabase=createClient();
   const {error}=await supabase.auth.signInWithOtp({
    email:email.trim(),
    options:{
     shouldCreateUser:true,
     emailRedirectTo:getAuthRedirectUrl(params.get("next"))
    }
   });
   if(error)throw error;
   setStep("sent");
   setNotice("We sent a secure sign-in link to "+email.trim()+". Open it on this device to finish signing in.");
  }catch(err){
   const message=err instanceof Error?err.message:"We couldn't send your sign-in link. Please try again.";
   setError(/rate limit|429|too many/i.test(message)
    ?"Too many sign-in emails have been requested. Please wait before trying again."
    :message);
  }finally{
   setBusy(false);
  }
 }

 return <div className="auth-card">
  <Link href="/" className="auth-brand" aria-label="Hygienic home">
   <span className="auth-brand-icon"><WasherMark/></span>
   <span className="auth-brand-copy"><strong>Hygienic</strong><small>Clean Today. Healthy Tomorrow.</small></span>
  </Link>
  <p className="auth-brand-promise">CLEANER <i/> HEALTHIER <i/> HAPPIER</p>

  <div className="auth-heading">
   <p className="eyebrow">YOUR HYGIENIC ACCOUNT</p>
   <h1>{step==="email"?"Sign in to your account":"Check your email."}</h1>
   <p className="auth-copy">{step==="email"?"Get started with Hygienic. Sign in or create an account with your email.":"We sent a secure sign-in link to "+email+". Open it on this device to finish signing in."}</p>
  </div>

  {step==="email"
   ?<form className="form-stack auth-form-stack" onSubmit={requestLink}>
     <label htmlFor="email">Email address</label>
     <div className="auth-input-wrap">
      <Mail size={19} strokeWidth={1.8} aria-hidden="true"/>
      <input id="email" type="email" autoComplete="email" required value={email} onChange={e=>setEmail(e.target.value)} placeholder="Enter your email address"/>
     </div>
     <Button className="button-wide auth-submit" loading={busy} loadingLabel="Sending sign-in link" endIcon={<ArrowRight size={18} aria-hidden="true"/>}>Send Magic Link</Button>
    </form>
   :<div className="form-stack auth-form-stack">
     <p className="form-notice" role="status">Check your inbox and spam folder. Use the newest email; older links may have expired.</p>
     <Button variant="quiet" type="button" onClick={()=>{setStep("email");setNotice("");setError("");}}>Use a different email</Button>
    </div>}

  {notice&&step==="email"&&<p className="form-notice" role="status">{notice}</p>}
  {error&&<p className="form-error" role="alert">{error}</p>}

  <div className="auth-divider" aria-hidden="true"><span/>or<span/></div>
  <div className="auth-security-note">
   <ShieldCheck size={25} strokeWidth={1.8} aria-hidden="true"/>
   <p>We’ll send you a secure link to sign in — no password needed.</p>
  </div>
  <p className="auth-footnote">Browse Hygienic without an account. Your account keeps orders, saved care and consultations together.</p>
  <Link href="/discover" className="auth-browse-link">Continue browsing <ArrowRight size={15} aria-hidden="true"/></Link>
 </div>;
}
