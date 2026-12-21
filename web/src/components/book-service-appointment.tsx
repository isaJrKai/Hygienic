"use client";
import {useEffect,useRef,useState} from "react";
import Link from "next/link";
import {useRouter} from "next/navigation";
import {Button} from "@/components/ui/button";
type Slot={slot_start:string;slot_end:string};
function kampalaDate(){
 const parts=new Intl.DateTimeFormat("en-CA",{timeZone:"Africa/Kampala",year:"numeric",month:"2-digit",day:"2-digit"}).formatToParts(new Date());
 const value=(type:string)=>parts.find(part=>part.type===type)?.value||"";
 return value("year")+"-"+value("month")+"-"+value("day");
}
function slotLabel(value:string){
 return new Intl.DateTimeFormat("en-UG",{weekday:"short",day:"numeric",month:"short",hour:"numeric",minute:"2-digit",timeZone:"Africa/Kampala"}).format(new Date(value));
}
export function BookServiceAppointment({offeringId,confirmationMode,isFree}:{offeringId:string;confirmationMode:string;isFree:boolean}){
 const router=useRouter();
 const bookingKey=useRef<string|null>(null);
 const [date,setDate]=useState(kampalaDate);
 const [slots,setSlots]=useState<Slot[]>([]);
 const [selected,setSelected]=useState("");
 const [loading,setLoading]=useState(false);
 const [busy,setBusy]=useState(false);
 const [error,setError]=useState("");
 const [notice,setNotice]=useState("");
 useEffect(()=>{
  let active=true;
  setLoading(true);setSelected("");setError("");setNotice("");
  bookingKey.current=null;
  const query=new URLSearchParams({from:date,to:date});
  fetch("/api/backend/v1/service-offerings/"+encodeURIComponent(offeringId)+"/slots?"+query.toString())
   .then(async response=>{
    const body=await response.json().catch(()=>null);
    if(!response.ok)throw new Error(body?.error?.message||"Availability is unavailable.");
    return (body?.data||[]) as Slot[];
   })
   .then(value=>{if(active)setSlots(value);})
   .catch(reason=>{if(active){setSlots([]);setError(reason instanceof Error?reason.message:"Availability is unavailable.");}})
   .finally(()=>{if(active)setLoading(false);});
  return ()=>{active=false;};
 },[offeringId,date]);
 useEffect(()=>{bookingKey.current=null;},[selected]);
 async function reserve(){
  if(!selected)return;
  setBusy(true);setError("");setNotice("");
  try{
   const response=await fetch("/api/backend/v1/service-appointments",{
    method:"POST",
    headers:{"content-type":"application/json","idempotency-key":bookingKey.current??(bookingKey.current=crypto.randomUUID())},
    body:JSON.stringify({offering_id:offeringId,scheduled_start:selected})
   });
   const body=await response.json().catch(()=>null);
   if(response.status===401){
    router.push("/sign-in?next="+encodeURIComponent("/services/"+offeringId));
    return;
   }
   if(!response.ok)throw new Error(body?.error?.message||"We couldn't place that booking. Choose another time.");
   const result=body.data;
   setNotice(result.status==="confirmed"?"Your appointment is confirmed.":"Your request has been sent. The provider needs to approve it.");
   bookingKey.current=null;
   setSelected("");
   setSlots(current=>current.filter(slot=>slot.slot_start!==selected));
  }catch(reason){
   setError(reason instanceof Error?reason.message:"Please try again.");
  }finally{setBusy(false);}
 }
 return <div className="booking-panel">
  <p className="eyebrow">CHOOSE A TIME</p>
  <label className="booking-label">Appointment date
   <input type="date" min={kampalaDate()} value={date} onChange={event=>setDate(event.target.value)}/>
  </label>
  {loading?<p className="care-muted">Checking availability…</p>:slots.length?
   <div className="slot-grid">{slots.map(slot=><Button key={slot.slot_start} type="button" variant="outline" className={"slot-choice"+(selected===slot.slot_start?" selected":"")} aria-pressed={selected===slot.slot_start} onClick={()=>setSelected(slot.slot_start)}>{slotLabel(slot.slot_start)}</Button>)}</div>:
   <p className="care-muted">{error?"We could not load availability.": "No available times on this date. Try another day."}</p>}
  {error&&<p className="form-error" role="alert">{error}</p>}
  {notice&&<><p className="form-notice" role="status">{notice}</p><Link className="text-link" href="/account/appointments">View your appointments →</Link></>}
  <Button type="button" className="button-wide" loading={busy} loadingLabel="Requesting appointment" disabled={loading||!selected} onClick={reserve}>Request appointment</Button>
  {confirmationMode==="provider_approval"&&<p className="care-muted">The provider will confirm your request before it becomes an appointment.</p>}
  {confirmationMode==="instant"&&<p className="care-muted">This provider confirms bookings automatically when a slot is still available.</p>}
  {!isFree&&<p className="care-muted">No payment is taken at booking.</p>}
 </div>;
}
