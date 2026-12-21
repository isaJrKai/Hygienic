"use client";
import {useState} from "react";
import {useRouter,useSearchParams} from "next/navigation";
import {createClient} from "@/lib/supabase/client";
import {Button} from "@/components/ui/button";
import {WasherMark} from "@/components/washer-mark";

function getAuthRedirectUrl(next:string|null){
 const siteUrl=process.env.NEXT_PUBLIC_SITE_URL||window.location.origin;
 const destination=new URL("/account",siteUrl);
 if(next?.startsWith("/")){
  const candidate=new URL(next,siteUrl);
  if(candidate.origin===destination.origin)return candidate.toString();
 }
 return destination.toString();
}

export function AuthForm(){
 const router=useRouter();const params=useSearchParams();const [email,setEmail]=useState("");const [code,setCode]=useState("");const [step,setStep]=useState<"email"|"verify">("email");const [busy,setBusy]=useState(false);const [notice,setNotice]=useState("");const [error,setError]=useState("");
 async function requestCode(event:React.FormEvent<HTMLFormElement>){
  event.preventDefault();setBusy(true);setError("");setNotice("");
  try{const supabase=createClient();const {error}=await supabase.auth.signInWithOtp({email:email.trim(),options:{shouldCreateUser:true,emailRedirectTo:getAuthRedirectUrl(params.get("next"))}});if(error)throw error;setStep("verify");setNotice("Check your inbox and follow the sign-in link. It will bring you back to Hygienic.");}
  catch(err){setError(err instanceof Error?err.message:"We couldn't send your code. Please try again.");}finally{setBusy(false);}
 }
 async function verifyCode(event:React.FormEvent<HTMLFormElement>){
  event.preventDefault();setBusy(true);setError("");setNotice("");
  try{const supabase=createClient();const {error}=await supabase.auth.verifyOtp({email:email.trim(),token:code.trim(),type:"email"});if(error)throw error;const next=params.get("next");router.replace(next&&next.startsWith("/")?next:"/account");router.refresh();}
  catch(err){setError(err instanceof Error?err.message:"That code could not be verified. Request another one.");}finally{setBusy(false);}
 }
 return <div className="auth-card"><div className="auth-emblem"><WasherMark/></div><p className="eyebrow">YOUR HYGIENIC ACCOUNT</p><h1>{step==="email"?"A simpler way to care.":"Check your email."}</h1><p className="auth-copy">{step==="email"?"Sign in or create an account with your email. No password to remember.":"Enter the one-time code we sent to "+email+"."}</p>
 {step==="email"?<form className="form-stack" onSubmit={requestCode}><label htmlFor="email">Email address</label><input id="email" type="email" autoComplete="email" required value={email} onChange={e=>setEmail(e.target.value)} placeholder="you@example.com"/><Button className="button-wide" loading={busy} loadingLabel="Sending code">Continue with email</Button></form>:<form className="form-stack" onSubmit={verifyCode}><label htmlFor="code">One-time code</label><input id="code" inputMode="numeric" autoComplete="one-time-code" required minLength={6} maxLength={8} value={code} onChange={e=>setCode(e.target.value)} placeholder="Enter your code"/><Button className="button-wide" loading={busy} loadingLabel="Verifying code">Verify and sign in</Button><Button variant="quiet" type="button" onClick={()=>{setStep("email");setCode("");setNotice("");}}>Use a different email</Button></form>}
 {notice&&<p className="form-notice" role="status">{notice}</p>}{error&&<p className="form-error" role="alert">{error}</p>}<p className="auth-footnote">Browse the marketplace without signing in. Your account keeps orders and consultations together.</p></div>;
}
