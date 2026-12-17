"use client";
import {useState} from "react";
import {MapPin} from "lucide-react";
import {Button} from "@/components/ui/button";
type Zone={id:string;name:string;division:string;fee_ugx:number;cod_allowed:boolean};
type Address={id:string;zone_id:string;label:string;recipient_name:string;recipient_phone_e164:string;landmark:string;street_detail?:string|null;is_default:boolean;zone_name:string;division:string;fee_ugx:number;cod_allowed:boolean};
export function AddressForm({zones,onCreated}:{zones:Zone[];onCreated:(address:Address)=>void}){
 const [form,setForm]=useState({zone_id:"",label:"Home",recipient_name:"",phone:"",landmark:"",street_detail:""});
 const [busy,setBusy]=useState(false);const [error,setError]=useState("");
 function update(k:keyof typeof form,v:string){setForm(p=>({...p,[k]:v}));}
 async function submit(e:React.FormEvent<HTMLFormElement>){
  e.preventDefault();setBusy(true);setError("");
  try{
   const r=await fetch("/api/backend/v1/addresses",{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify(form)});
   const b=await r.json().catch(()=>null);
   if(r.status===401)throw new Error("Please sign in again to save this address.");
   if(!r.ok)throw new Error(b?.error?.message||"We couldn't save this address.");
   onCreated(b.data as Address);
   setForm({zone_id:"",label:"Home",recipient_name:"",phone:"",landmark:"",street_detail:""});
  }catch(e){setError(e instanceof Error?e.message:"Please check your address details.");}
  finally{setBusy(false);}
 }
 if(!zones.length)return <div className="soft-empty"><span><MapPin size={20}/></span><div><strong>Delivery areas aren't active yet.</strong><p>Hygienic will accept delivery addresses after local delivery zones and fees have been configured.</p></div></div>;
 return <form className="address-form" onSubmit={submit}>
  <div className="form-grid">
   <label>Address label<input required maxLength={40} value={form.label} onChange={e=>update("label",e.target.value)} placeholder="Home, work…"/></label>
   <label>Recipient name<input required maxLength={80} value={form.recipient_name} onChange={e=>update("recipient_name",e.target.value)}/></label>
   <label>Phone number<input required type="tel" minLength={7} maxLength={24} value={form.phone} onChange={e=>update("phone",e.target.value)} placeholder="+256 7…"/></label>
   <label>Delivery area<select required value={form.zone_id} onChange={e=>update("zone_id",e.target.value)}><option value="">Choose a verified delivery area</option>{zones.map(z=><option key={z.id} value={z.id}>{z.name} · {z.division}</option>)}</select></label>
   <label className="span-two">Landmark / directions<textarea required minLength={3} maxLength={300} rows={2} value={form.landmark} onChange={e=>update("landmark",e.target.value)} placeholder="Nearby building, road, or landmark"/></label>
   <label className="span-two">Street / building detail (optional)<textarea maxLength={300} rows={2} value={form.street_detail} onChange={e=>update("street_detail",e.target.value)} placeholder="Apartment, floor, unit or additional detail"/></label>
  </div>
  {error&&<p className="form-error" role="alert">{error}</p>}
  <Button loading={busy} loadingLabel="Saving address" disabled={!form.zone_id}>Save delivery address</Button>
 </form>;
}