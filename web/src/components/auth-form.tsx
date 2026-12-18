"use client";

import {useState} from "react";
import {useSearchParams} from "next/navigation";
import {createClient} from "@/lib/supabase/client";
import {Button} from "@/components/ui/button";
import {WasherMark} from "@/components/washer-mark";

export function AuthForm(){
 const params=useSearchParams();
 const [email,setEmail]=useState("");
 const [step,setStep]=useState<"email"|"sent">("email");
 const [busy,setBusy]=useState(false);
 const [notice,setNotice]=useState("");
 const [error,setError]=useState("");

 const callbackError=params.get("error")==="auth_callback";

 async function sendLink(){
  setBusy(true);
  setError("");
  setNotice("");
  try{
   const callbackUrl=new URL("/auth/callback",window.location.origin);
   const next=params.get("next");
   if(next&&next.startsWith("/")&&!next.startsWith("//")){
    callbackUrl.searchParams.set("next",next);
   }
   const supabase=createClient();
   const {error}=await supabase.auth.signInWithOtp({
    email:email.trim(),
    options:{
     shouldCreateUser:true,
     emailRedirectTo:callbackUrl.toString()
    }
   });
   if(error)throw error;
   setStep("sent");
   setNotice("A secure sign-in link has been sent to "+email.trim()+".");
  }catch(err){
   setError(err instanceof Error?err.message:"We couldn't send your sign-in link. Please try again.");
  }finally{
   setBusy(false);
  }
 }

 async function handleSubmit(event:React.FormEvent<HTMLFormElement>){
  event.preventDefault();
  await sendLink();
 }

 return <div className="auth-card">
  <div className="auth-emblem"><WasherMark/></div>
  <p className="eyebrow">YOUR HYGIENIC ACCOUNT</p>
  <h1>{step==="email"?"A simpler way to care.":"Check your email."}</h1>
  <p className="auth-copy">
   {step==="email"
    ?"Sign in or create an account with your email. No password to remember."
    :"Open the sign-in link we sent to "+email.trim()+". You'll return to Hygienic automatically."}
  </p>
  {step==="email"
   ?<form className="form-stack" onSubmit={handleSubmit}>
     <label htmlFor="email">Email address</label>
     <input id="email" type="email" autoComplete="email" required value={email} onChange={e=>setEmail(e.target.value)} placeholder="you@example.com"/>
     <Button className="button-wide" loading={busy} loadingLabel="Sending link">Continue with email</Button>
    </form>
   :<div className="form-stack">
     <Button className="button-wide" loading={busy} loadingLabel="Sending another link" onClick={sendLink}>Resend sign-in link</Button>
     <Button variant="quiet" type="button" onClick={()=>{setStep("email");setNotice("");setError("");}}>Use a different email</Button>
    </div>}
  {callbackError&&<p className="form-error" role="alert">That sign-in link could not be completed. Request a new link and open the newest email.</p>}
  {notice&&<p className="form-notice" role="status">{notice}</p>}
  {error&&<p className="form-error" role="alert">{error}</p>}
  <p className="auth-footnote">Browse the marketplace without signing in. Your account keeps orders and consultations together.</p>
 </div>;
}
