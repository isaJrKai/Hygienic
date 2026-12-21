"use client";
import {useState} from "react";
import {useRouter} from "next/navigation";
import {Button} from "@/components/ui/button";

export function ServiceAppointmentActions({appointmentId,status,version}:{appointmentId:string;status:string;version:number}){
 const [busy,setBusy]=useState(false);
 const [error,setError]=useState("");
 const router=useRouter();
 const canCancel=status==="requested"||status==="confirmed";
 async function cancel(){
  if(!canCancel||busy)return;
  setBusy(true);setError("");
  try{
   const response=await fetch("/api/backend/v1/service-appointments/"+encodeURIComponent(appointmentId)+"/status",{
    method:"PATCH",
    headers:{"content-type":"application/json"},
    body:JSON.stringify({status:"cancelled",expected_version:version,cancel_reason_code:"customer_cancelled"})
   });
   const body=await response.json().catch(()=>null);
   if(!response.ok)throw new Error(body?.error?.message||"This appointment has changed. Refresh and try again.");
   router.refresh();
  }catch(reason){
   setError(reason instanceof Error?reason.message:"Please try again.");
  }finally{
   setBusy(false);
  }
 }
 return <div className="booking-actions">
  {canCancel&&<Button type="button" variant="outline" size="sm" loading={busy} loadingLabel="Cancelling" onClick={cancel}>Cancel appointment</Button>}
  {error&&<p className="form-error" role="alert">{error}</p>}
 </div>;
}
