"use client";
import {useState} from "react";
import {useRouter} from "next/navigation";
import {CheckCircle2} from "lucide-react";
import {Button} from "@/components/ui/button";
export function VendorRegisterForm(){
 const [busy,setBusy]=useState(false);const [error,setError]=useState("");const [done,setDone]=useState(false);
 const [form,setForm]=useState({name:"",slug:"",tagline:"",description:"",division:"central",pickup_address:"",contact_phone:""});const router=useRouter();
 function update(key:keyof typeof form,value:string){setForm(current=>({...current,[key]:value}));}
 async function submit(event:React.FormEvent<HTMLFormElement>){
  event.preventDefault();setBusy(true);setError("");
  try{const response=await fetch("/api/backend/v1/vendors/register",{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify(form)});const body=await response.json().catch(()=>null);if(response.status===401){router.push("/sign-in?next=%2Fshop%2Fregister");return;}if(!response.ok)throw new Error(body?.error?.message||"We couldn't submit your application.");setDone(true);}
  catch(err){setError(err instanceof Error?err.message:"Please try again.");}finally{setBusy(false);}
 }
 if(done)return <div className="form-success"><span><CheckCircle2 size={28}/></span><h2>Your application is in.</h2><p>Thank you for applying. Hygienic will review your details before your shop can publish products.</p></div>;
 return <form className="partner-form" onSubmit={submit}>
 <div className="form-section-heading"><span>01</span><div><h2>Your business</h2><p>Help customers recognise your shop.</p></div></div>
 <div className="form-grid"><label>Shop name<input required minLength={2} maxLength={100} value={form.name} onChange={e=>update("name",e.target.value)}/></label><label>Shop URL name<input required minLength={3} maxLength={50} value={form.slug} onChange={e=>update("slug",e.target.value.toLowerCase().replace(/[^a-z0-9-]/g,"-"))} placeholder="your-shop-name"/></label><label className="span-two">Short introduction<input maxLength={140} value={form.tagline} onChange={e=>update("tagline",e.target.value)} placeholder="A short line about your shop"/></label><label className="span-two">About your shop<textarea rows={4} maxLength={2000} value={form.description} onChange={e=>update("description",e.target.value)}/></label></div>
 <div className="form-section-heading"><span>02</span><div><h2>Where to find you</h2><p>We use this for shop verification and fulfilment.</p></div></div>
 <div className="form-grid"><label>Kampala area<select value={form.division} onChange={e=>update("division",e.target.value)}><option value="central">Central</option><option value="nakawa">Nakawa</option><option value="makindye">Makindye</option><option value="rubaga">Rubaga</option><option value="kawempe">Kawempe</option><option value="wakiso">Wakiso</option></select></label><label>Business phone<input required type="tel" value={form.contact_phone} onChange={e=>update("contact_phone",e.target.value)} placeholder="+256…"/></label><label className="span-two">Pickup address<textarea required minLength={5} maxLength={300} rows={3} value={form.pickup_address} onChange={e=>update("pickup_address",e.target.value)} placeholder="Building, street, landmark and neighbourhood"/></label></div>
 {error&&<p className="form-error" role="alert">{error}</p>}<div className="partner-form-submit"><p>Applications are reviewed before approval. Submission does not guarantee publication.</p><Button loading={busy} loadingLabel="Submitting application">Submit shop application</Button></div></form>;
}