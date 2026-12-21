"use client";
import {useState} from "react";
import {useSearchParams} from "next/navigation";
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
  ? configuredSiteUrl.replace(/\/+$/,"")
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
 const [error,setError]=useState(params.get("error")==="auth_callback"?"That sign-in link could not be completed. Please request a fresh link.":"");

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
  <div className="auth-emblem"><WasherMark/></div>
  <p className="eyebrow">YOUR HYGIENIC ACCOUNT</p>
  <h1>{step==="email"?"A simpler way to care.":"Check your email."}</h1>
  <p className="auth-copy">{step==="email"?"Sign in or create an account with your email. No password to remember.":"Open the sign-in link we sent to "+email+". It will return you to Hygienic automatically."}</p>
  {step==="email"
   ?<form className="form-stack" onSubmit={requestLink}>
     <label htmlFor="email">Email address</label>
     <input id="email" type="email" autoComplete="email" required value={email} onChange={e=>setEmail(e.target.value)} placeholder="you@example.com"/>
     <Button className="button-wide" loading={busy} loadingLabel="Sending sign-in link">Continue with email</Button>
    </form>
   :<div className="form-stack">
     <p className="form-notice" role="status">Check your inbox and spam folder. Use the newest email; older links may have expired.</p>
     <Button variant="quiet" type="button" onClick={()=>{setStep("email");setNotice("");setError("");}}>Use a different email</Button>
    </div>}
  {notice&&step==="email"&&<p className="form-notice" role="status">{notice}</p>}
  {error&&<p className="form-error" role="alert">{error}</p>}
  <p className="auth-footnote">Browse the marketplace without signing in. Your account keeps orders and consultations together.</p>
 </div>;
}
