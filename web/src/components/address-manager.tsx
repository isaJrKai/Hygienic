"use client";
import {useState} from "react";
import {AddressForm} from "@/components/address-form";
import {formatUGX} from "@/lib/format";
import {MapPin,Plus} from "lucide-react";
import {Button} from "@/components/ui/button";
type Address={id:string;zone_id:string;label:string;recipient_name:string;recipient_phone_e164:string;landmark:string;street_detail?:string|null;is_default:boolean;zone_name:string;division:string;fee_ugx:number;cod_allowed:boolean};
type Zone={id:string;name:string;division:string;fee_ugx:number;cod_allowed:boolean};
export function AddressManager({initialAddresses,zones}:{initialAddresses:Address[];zones:Zone[]}){
 const [addresses,setAddresses]=useState(initialAddresses);const [adding,setAdding]=useState(initialAddresses.length===0);
 return <div className="address-manager">
  <section className="address-list">
   {addresses.length?addresses.map(a=><article className="saved-address-card" key={a.id}><div><span className="eyebrow">{a.label.toUpperCase()}</span><strong>{a.recipient_name}</strong><p>{a.recipient_phone_e164}</p><p>{a.landmark}{a.street_detail?", "+a.street_detail:""}</p><small>{a.zone_name}, {a.division} · {formatUGX(a.fee_ugx)} delivery</small></div><div className="address-tags">{a.is_default&&<span className="status-pill">Default</span>}<span className="status-pill">{a.cod_allowed?"Cash on delivery":"No cash on delivery"}</span></div></article>):<div className="soft-empty"><span><MapPin size={20}/></span><div><strong>No saved addresses.</strong><p>Add a verified delivery address to see accurate delivery options at checkout.</p></div></div>}
  </section>
  {!adding&&zones.length>0&&<Button type="button" startIcon={<Plus size={16}/>} onClick={()=>setAdding(true)}>Add delivery address</Button>}
  {adding&&<section className="address-add-panel"><div className="section-heading"><div><p className="eyebrow">NEW DELIVERY ADDRESS</p><h2>Where can we find you?</h2></div></div><AddressForm zones={zones} onCreated={a=>{setAddresses(p=>[a,...p]);setAdding(false);}}/><Button variant="quiet" type="button" onClick={()=>setAdding(false)}>Cancel</Button></section>}
 </div>;
}