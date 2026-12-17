"use client";
import {useState} from "react";
import {useRouter} from "next/navigation";
import {Button} from "@/components/ui/button";
export function VendorOrderActions({orderId,status,version}:{orderId:string;status:string;version:number}){
 const [busy,setBusy]=useState(false);const [error,setError]=useState("");const router=useRouter();
 const next=status==="paid"||status==="cod_confirmed"?"packing":status==="packing"?"out_for_delivery":null;
 const label=next==="packing"?"Mark as packing":next==="out_for_delivery"?"Mark out for delivery":null;
 async function update(nextStatus:string){setBusy(true);setError("");try{const r=await fetch("/api/backend/v1/vendor/orders/"+encodeURIComponent(orderId)+"/status",{method:"PATCH",headers:{"content-type":"application/json"},body:JSON.stringify({status:nextStatus,expected_version:version})});const body=await r.json().catch(()=>null);if(!r.ok)throw new Error(body?.error?.message||"Order update failed. Refresh and try again.");router.refresh();}catch(e){setError(e instanceof Error?e.message:"Please try again.");}finally{setBusy(false);}}
 return <div className="order-action-area">{label&&<Button loading={busy} loadingLabel="Updating order" onClick={()=>update(next!)}>{label}</Button>}{status==="out_for_delivery"&&<span className="form-notice">Order is marked for delivery.</span>}{error&&<p className="form-error" role="alert">{error}</p>}</div>;
}