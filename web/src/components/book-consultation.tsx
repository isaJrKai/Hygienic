"use client";

import {useEffect,useMemo,useState} from "react";
import {useRouter} from "next/navigation";
import type {PublicService,SpecialistCareCategory} from "@/lib/api";
import {Button} from "@/components/ui/button";

type Slot={slot_start:string;slot_end:string};
type Props={
 specialistId:string;
 specialistSlug:string;
 service:PublicService;
 specialistScope:string;
 categories:SpecialistCareCategory[];
};

function localDate(){
 const d=new Date();
 return [d.getFullYear(),String(d.getMonth()+1).padStart(2,"0"),String(d.getDate()).padStart(2,"0")].join("-");
}
function slotLabel(value:string){
 return new Intl.DateTimeFormat("en-UG",{
  weekday:"short",day:"numeric",month:"short",hour:"numeric",minute:"2-digit",timeZone:"Africa/Kampala"
 }).format(new Date(value));
}

export function BookConsultation({specialistId,specialistSlug,service,specialistScope,categories}:Props){
 const router=useRouter();
 const requiresCategory=specialistScope==="clinical";
 const [date,setDate]=useState(localDate);
 const [categoryId,setCategoryId]=useState(categories.length===1?categories[0].id:"");
 const [slots,setSlots]=useState<Slot[]>([]);
 const [selected,setSelected]=useState("");
 const [reason,setReason]=useState("");
 const [ageConfirmed,setAgeConfirmed]=useState(false);
 const [loading,setLoading]=useState(false);
 const [busy,setBusy]=useState(false);
 const [error,setError]=useState("");
 const [done,setDone]=useState("");
 const selectedCategory=categories.find(category=>category.id===categoryId);
 const needsAgeConfirmation=selectedCategory?.age_scope==="adult_only";

 const range=useMemo(()=>({from:date,to:date}),[date]);

 useEffect(()=>{
  let active=true;
  setSelected("");
  setSlots([]);
  setError("");

  if(requiresCategory&&!categoryId){
   setLoading(false);
   return ()=>{active=false;};
  }

  setLoading(true);
  const query=new URLSearchParams({service_id:service.id,from:range.from,to:range.to});
  if(categoryId)query.set("category_id",categoryId);

  fetch("/api/backend/v1/specialists/"+encodeURIComponent(specialistId)+"/slots?"+query.toString())
   .then(async response=>{
    const body=await response.json().catch(()=>null);
    if(!response.ok)throw new Error(body?.error?.message||"Availability is unavailable.");
    return (body?.data||[]) as Slot[];
   })
   .then(value=>{if(active)setSlots(value);})
   .catch(cause=>{
    if(active){
     setSlots([]);
     setError(cause instanceof Error?cause.message:"Availability is unavailable.");
    }
   })
   .finally(()=>{if(active)setLoading(false);});

  return ()=>{active=false;};
 },[specialistId,service.id,range,categoryId,requiresCategory]);

 async function book(){
  setBusy(true);
  setError("");
  setDone("");
  try{
   if(requiresCategory&&!categoryId)throw new Error("Choose the care area for this appointment.");
   if(!selected)throw new Error("Choose an available appointment time.");
   if(reason.trim().length<5)throw new Error("Please share a short reason for your appointment.");

   const response=await fetch("/api/backend/v1/bookings",{
    method:"POST",
    headers:{"content-type":"application/json","idempotency-key":crypto.randomUUID()},
    body:JSON.stringify({
     specialist_id:specialistId,
     service_id:service.id,
     category_id:categoryId||null,
     scheduled_start:selected,
     payment_method:"free",
     reason:reason.trim(),
     age_confirmed:needsAgeConfirmation?ageConfirmed:false,
     guardian_user_id:null,
     payer_phone:null
    })
   });
   const body=await response.json().catch(()=>null);
   if(response.status===401){
    const nextPath="/specialists/"+encodeURIComponent(specialistSlug)+"?service="+encodeURIComponent(service.id)+"#service-"+encodeURIComponent(service.id);
    router.push("/sign-in?next="+encodeURIComponent(nextPath));
    return;
   }
   if(!response.ok)throw new Error(body?.error?.message||"We couldn't place that booking.");
   setDone("Your appointment is confirmed. Booking "+body.data.booking_number+".");
   setSlots([]);
   setSelected("");
  }catch(cause){
   setError(cause instanceof Error?cause.message:"Please try again.");
  }finally{
   setBusy(false);
  }
 }

 const today=localDate();
 return <div className="booking-panel">
  <p className="eyebrow">BOOK THIS FREE CONSULTATION</p>
  {requiresCategory&&(
   categories.length?(
    <label className="booking-label">
     Choose the care area
     <select value={categoryId} onChange={event=>{setCategoryId(event.target.value);setAgeConfirmed(false);}}>
      <option value="">Select a care area</option>
      {categories.map(category=><option key={category.id} value={category.id}>{category.name}</option>)}
     </select>
    </label>
   ):<p className="care-muted">This specialist has no approved clinical care categories available for booking yet.</p>
  )}
  <label className="booking-label">
   Choose a date
   <input type="date" min={today} value={date} onChange={event=>setDate(event.target.value)}/>
  </label>
  {loading?<p className="care-muted">Checking available times…</p>:slots.length?(
   <div className="slot-grid">
    {slots.map(slot=><button key={slot.slot_start} type="button" className="appointment-slot"
     aria-pressed={selected===slot.slot_start} onClick={()=>setSelected(slot.slot_start)}>
     {slotLabel(slot.slot_start)}
    </button>)}
   </div>
  ):<p className="care-muted">{error?"We could not load availability.":requiresCategory&&!categoryId?"Choose a care area to see relevant appointment times.":"No available times for this date. Try another day."}</p>}
  <label className="booking-label">
   What would you like support with?
   <textarea rows={3} minLength={5} maxLength={3000} value={reason}
    onChange={event=>setReason(event.target.value)}
    placeholder="Share a little context for the specialist. Keep it relevant to this appointment."/>
  </label>
  {needsAgeConfirmation&&(
   <label className="age-confirm">
    <input type="checkbox" checked={ageConfirmed} onChange={event=>setAgeConfirmed(event.target.checked)}/>
    <span>I confirm that I am 18 or older.</span>
   </label>
  )}
  {error&&<p className="form-error" role="alert">{error}</p>}
  {done&&<p className="form-notice" role="status">{done}</p>}
  <Button type="button" className="button-wide" loading={busy} loadingLabel="Confirming appointment"
   disabled={loading||!selected||reason.trim().length<5||(requiresCategory&&!categoryId)||(needsAgeConfirmation&&!ageConfirmed)}
   onClick={book}>
   Confirm free appointment
  </Button>
 </div>;
}
