"use client";

import {useState} from "react";
import {useRouter,useSearchParams} from "next/navigation";
import type {EmailOtpType} from "@supabase/supabase-js";
import {ArrowRight,ShieldCheck} from "lucide-react";
import {createClient} from "@/lib/supabase/client";
import {Button} from "@/components/ui/button";

function getSafeNextPath(value:string|null):string{
  if(!value||!value.startsWith("/")||value.startsWith("//"))return "/account";
  try{
    const destination=new URL(value,window.location.origin);
    if(destination.origin===window.location.origin){
      return destination.pathname+destination.search+destination.hash;
    }
  }catch{/* Use the account page for malformed destinations. */}
  return "/account";
}

export function ConfirmEmailLink(){
  const params=useSearchParams();
  const router=useRouter();
  const tokenHash=params.get("token_hash");
  const code=params.get("code");
  const requestedType=params.get("type");
  const otpType:EmailOtpType=requestedType==="signup"?"signup":"email";
  const [busy,setBusy]=useState(false);
  const [error,setError]=useState("");

  async function completeSignIn(){
    if((!tokenHash&&!code)||busy)return;
    setBusy(true);
    setError("");
    try{
      const supabase=createClient();
      const {data,error:verifyError}=tokenHash
        ? await supabase.auth.verifyOtp({token_hash:tokenHash,type:otpType})
        : await supabase.auth.exchangeCodeForSession(code!);
      if(verifyError)throw verifyError;
      if(!data.session)throw new Error("The sign-in session could not be established. Request a new link.");
      router.replace(getSafeNextPath(params.get("next")));
      router.refresh();
    }catch(err){
      const message=err instanceof Error?err.message:"This sign-in link is invalid or has expired. Request a new one.";
      setError(/pkce code verifier not found/i.test(message)
        ? "This email contains an older sign-in link that requires the original browser session. Request a fresh link. If this keeps happening, the Supabase Magic Link and Confirm Signup email templates need to use the token-hash link."
        : message);
    }finally{
      setBusy(false);
    }
  }

  return <section className="auth-card" aria-labelledby="confirm-heading">
    <div className="auth-brand">
      <span className="auth-brand-icon"><ShieldCheck size={25} aria-hidden="true"/></span>
      <span className="auth-brand-copy"><strong>Hygienic</strong><small>Secure sign-in</small></span>
    </div>
    <div className="auth-heading">
      <p className="eyebrow">ONE LAST STEP</p>
      <h1 id="confirm-heading">Complete your sign-in.</h1>
      <p className="auth-copy">Your email link is ready. Continue below to securely open your Hygienic account.</p>
    </div>
    {!tokenHash&&!code
      ? <p className="form-error" role="alert">This link is incomplete. Please request a fresh sign-in email.</p>
      : <Button className="button-wide auth-submit" disabled={busy} onClick={completeSignIn}>
          {busy?"Signing you in…":"Continue to Hygienic"} <ArrowRight size={18} aria-hidden="true"/>
        </Button>}
    {error&&<p className="form-error" role="alert">{error}</p>}
    <p className="auth-security-note"><ShieldCheck size={22} aria-hidden="true"/> The link is only used when you press the button, so email security scanners cannot sign you in or consume it automatically.</p>
  </section>;
}
