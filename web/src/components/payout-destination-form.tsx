"use client";
import {useState} from "react";
import {Button} from "@/components/ui/button";
export function PayoutDestinationForm(){
 const [phone,setPhone]=useState("");const [network,setNetwork]=useState("mtn");const [busy,setBusy]=useState(false);const [error,setError]=useState("");const [notice,setNotice]=useState("");
 async function submit(e:React.FormEvent<HTMLFormElement>){e.preventDefault();setBusy(true);setError("");setNotice("");try{
  const r=await fetch("/api/backend/v1/vendor/payout-destination",{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify({phone,network})});
  const b=await r.json().catch(()=>null);if(!r.ok)throw new Error(b?.error?.message||"The payout change request could not be submitted.");
  setPhone("");setNotice("Your payout destination change request has been submitted for independent review. Your current payout details have not been changed.");
 }catch(e){setError(e instanceof Error?e.message:"Please check the details and try again.");}finally{setBusy(false);}}
 return <form className="partner-form" onSubmit={submit}><div className="form-section-heading"><span>01</span><div><h2>Request a payout destination change</h2><p>Changes are independently reviewed before they take effect.</p></div></div>
 <div className="form-grid"><label>Mobile money network<select value={network} onChange={e=>setNetwork(e.target.value)}><option value="mtn">MTN Mobile Money</option><option value="airtel">Airtel Money</option></select></label><label>Registered mobile number<input type="tel" required minLength={7} maxLength={24} value={phone} onChange={e=>setPhone(e.target.value)} placeholder="+256 7…"/></label></div>
 <div className="form-review-note"><strong>Security note</strong><p>This submits a request only. The existing destination stays in place until an authorised second reviewer approves the change. Never share your mobile money PIN or one-time code.</p></div>
 {error&&<p className="form-error" role="alert">{error}</p>}{notice&&<p className="form-notice" role="status">{notice}</p>}
 <div className="partner-form-submit"><p>Hygienic will record and audit the request.</p><Button loading={busy} loadingLabel="Submitting request">Request review</Button></div></form>;
}