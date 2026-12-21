"use client";

import {useState} from "react";
import Link from "next/link";
import {useRouter,useSearchParams} from "next/navigation";
import {ArrowRight,Mail,ShieldCheck} from "lucide-react";
import {createClient} from "@/lib/supabase/client";
import {Button} from "@/components/ui/button";
import {WasherMark} from "@/components/washer-mark";

function getSafeNextPath(next:string|null){
 if(!next||!next.startsWith("/")||next.startsWith("//"))return "/account";
 try{
  const destination=new URL(next,window.location.origin);
  if(destination.origin===window.location.origin){
   return destination.pathname+destination.search+destination.hash;
  }
 }catch{/* Fall through to the account page. */}
 return "/account";
}

function getFriendlyAuthError(error:unknown,fallback:string){
 const message=error instanceof Error?error.message:"";
 if(/rate limit|too many|429/i.test(message)){
  return "Too many codes have been requested. Please wait a little while before trying again.";
 }
 if(/email address not authorized/i.test(message)){
  return "Email delivery is not configured for this address yet. Please contact Hygienic support.";
 }
 if(/otp|token|expired|invalid/i.test(message)){
  return "That code is incorrect or has expired. Check the latest email or request a new code.";
 }
 return message||fallback;
}

export function AuthForm(){
 const params=useSearchParams();
 const router=useRouter();
 const [email,setEmail]=useState("");
 const [code,setCode]=useState("");
 const [step,setStep]=useState<"email"|"code">("email");
 const [busy,setBusy]=useState(false);
 const [notice,setNotice]=useState("");
 const [error,setError]=useState(
  params.get("error")==="auth_callback"
   ? "That sign-in attempt could not be completed. Please request a new code."
   : ""
 );

 async function sendCode(event?:React.FormEvent<HTMLFormElement>){
  event?.preventDefault();
  const normalizedEmail=email.trim();
  if(!normalizedEmail)return;
  setBusy(true);setError("");setNotice("");
  try{
   const supabase=createClient();
   const {error}=await supabase.auth.signInWithOtp({
    email:normalizedEmail,
    options:{shouldCreateUser:true}
   });
   if(error)throw error;
   setCode("");
   setStep("code");
   setNotice("We sent a six-digit sign-in code to "+normalizedEmail+". Enter it below to continue.");
  }catch(err){
   setError(getFriendlyAuthError(err,"We couldn't send your sign-in code. Please try again."));
  }finally{
   setBusy(false);
  }
 }

 async function verifyCode(event:React.FormEvent<HTMLFormElement>){
  event.preventDefault();
  if(code.length!==6||busy)return;
  setBusy(true);setError("");setNotice("");
  try{
   const supabase=createClient();
   const {data,error}=await supabase.auth.verifyOtp({
    email:email.trim(),
    token:code,
    type:"email"
   });
   if(error)throw error;
   if(!data.session)throw new Error("The sign-in session could not be established. Request a new code.");
   router.replace(getSafeNextPath(params.get("next")));
   router.refresh();
  }catch(err){
   setError(getFriendlyAuthError(err,"We couldn't verify that code. Please try again."));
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
   <h1>{step==="email"?"Sign in to your account":"Enter your sign-in code."}</h1>
   <p className="auth-copy">{step==="email"
    ?"Get started with Hygienic. Sign in or create an account with your email."
    :"Enter the six-digit code we sent to "+email+". No link to open and no password to remember."}</p>
  </div>

  {step==="email"
   ?<form className="form-stack auth-form-stack" onSubmit={sendCode}>
     <label htmlFor="email">Email address</label>
     <div className="auth-input-wrap">
      <Mail size={19} strokeWidth={1.8} aria-hidden="true"/>
      <input id="email" type="email" autoComplete="email" required value={email} onChange={e=>setEmail(e.target.value)} placeholder="Enter your email address"/>
     </div>
     <Button className="button-wide auth-submit" type="submit" loading={busy} loadingLabel="Sending code" endIcon={<ArrowRight size={18} aria-hidden="true"/>}>Send sign-in code</Button>
    </form>
   :<div className="form-stack auth-form-stack">
     <form className="form-stack auth-form-stack" onSubmit={verifyCode}>
      <label htmlFor="email-otp">Six-digit verification code</label>
      <div className="auth-input-wrap">
       <ShieldCheck size={19} strokeWidth={1.8} aria-hidden="true"/>
       <input
        id="email-otp"
        name="token"
        type="text"
        inputMode="numeric"
        autoComplete="one-time-code"
        pattern="[0-9]{6}"
        maxLength={6}
        required
        value={code}
        onChange={e=>setCode(e.target.value.replace(/\\D/g,"").slice(0,6))}
        placeholder="Enter 6-digit code"
        aria-describedby="otp-help"
       />
      </div>
      <p id="otp-help" className="form-notice" role="status">Check your inbox and spam folder. The newest code is the one to use.</p>
      <Button className="button-wide auth-submit" type="submit" loading={busy} loadingLabel="Verifying code" disabled={code.length!==6} endIcon={<ArrowRight size={18} aria-hidden="true"/>}>Verify and sign in</Button>
     </form>
     <div className="form-button-group">
      <Button variant="quiet" type="button" loading={busy} onClick={()=>sendCode()}>Resend code</Button>
      <Button variant="quiet" type="button" disabled={busy} onClick={()=>{setStep("email");setCode("");setNotice("");setError("");}}>Use a different email</Button>
     </div>
    </div>}

  {notice&&<p className="form-notice" role="status">{notice}</p>}
  {error&&<p className="form-error" role="alert">{error}</p>}

  <div className="auth-divider" aria-hidden="true"><span/>secure email verification<span/></div>
  <div className="auth-security-note">
   <ShieldCheck size={25} strokeWidth={1.8} aria-hidden="true"/>
   <p>Your one-time code verifies your email without opening a sign-in link.</p>
  </div>
  <p className="auth-footnote">Browse Hygienic without an account. Your account keeps orders, saved care and consultations together.</p>
  <Link href="/discover" className="auth-browse-link">Continue browsing <ArrowRight size={15} aria-hidden="true"/></Link>
 </div>;
}
