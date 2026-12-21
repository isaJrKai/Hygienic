"use client";

import {useEffect,useRef,useState,type FormEvent} from "react";
import Link from "next/link";
import {useRouter} from "next/navigation";
import {CalendarDays} from "lucide-react";
import {Button} from "@/components/ui/button";

const weekDays=[
 {weekday:0,label:"Monday"},{weekday:1,label:"Tuesday"},{weekday:2,label:"Wednesday"},
 {weekday:3,label:"Thursday"},{weekday:4,label:"Friday"},{weekday:5,label:"Saturday"},{weekday:6,label:"Sunday"}
];
function slugify(value:string){return value.toLowerCase().trim().replace(/[^a-z0-9]+/g,"-").replace(/^-|-$/g,"").slice(0,50);}
function minute(value:string){const [hours,minutes]=value.split(":").map(Number);return hours*60+minutes;}
function timeValue(value:number){return String(Math.floor(value/60)).padStart(2,"0")+":"+String(value%60).padStart(2,"0");}
function money(value:number,isFree:boolean){return isFree?"Free":"UGX "+value.toLocaleString("en-UG");}
function dateLabel(value:string){return new Intl.DateTimeFormat("en-UG",{weekday:"short",day:"numeric",month:"short",year:"numeric",hour:"numeric",minute:"2-digit",timeZone:"Africa/Kampala"}).format(new Date(value));}

type DayChoice={weekday:number;label:string;enabled:boolean;start:string;end:string};
export function ProviderSetupForm(){
 const router=useRouter();
 const requestKey=useRef<string|null>(null);
 const [displayName,setDisplayName]=useState("");const [slug,setSlug]=useState("");const [slugEdited,setSlugEdited]=useState(false);
 const [providerKind,setProviderKind]=useState("organisation");const [summary,setSummary]=useState("");const [description,setDescription]=useState("");
 const [phone,setPhone]=useState("");const [email,setEmail]=useState("");const [locationName,setLocationName]=useState("Main location");const [address,setAddress]=useState("");const [area,setArea]=useState("");
 const [offeringTitle,setOfferingTitle]=useState("");const [offeringSummary,setOfferingSummary]=useState("");const [offeringDescription,setOfferingDescription]=useState("");
 const [deliveryMode,setDeliveryMode]=useState("in_person");const [duration,setDuration]=useState("60");const [priceMode,setPriceMode]=useState("paid");const [price,setPrice]=useState("1000");
 const [days,setDays]=useState<DayChoice[]>(weekDays.map(day=>({...day,enabled:false,start:"09:00",end:"17:00"})));
 const [busy,setBusy]=useState(false);const [error,setError]=useState("");
 function changeDay(weekday:number,patch:Partial<DayChoice>){setDays(current=>current.map(day=>day.weekday===weekday?{...day,...patch}:day));}
 async function submit(event:FormEvent<HTMLFormElement>){
  event.preventDefault();setError("");
  const availability=days.filter(day=>day.enabled).map(day=>({weekday:day.weekday,start_minute:minute(day.start),end_minute:minute(day.end),slot_interval_minutes:15}));
  if(slugify(slug).length<3){setError("Choose a provider address with at least three letters or numbers.");return;}
  if(slugify(offeringTitle).length<3){setError("Use a service title that creates a three-character address.");return;}
  if(!availability.length){setError("Select at least one day when customers can book you.");return;}
  if(availability.some(rule=>rule.end_minute<=rule.start_minute)){setError("Each closing time must be later than its opening time.");return;}
  const isFree=priceMode==="free";const amount=isFree?0:Number(price);
  if(!isFree&&(!Number.isInteger(amount)||amount<1000)){setError("Paid appointments must be at least UGX 1,000.");return;}
  setBusy(true);
  try{
   const key=requestKey.current??crypto.randomUUID();requestKey.current=key;
   const response=await fetch("/api/backend/v1/service-providers/setup",{method:"POST",headers:{"content-type":"application/json","idempotency-key":key},body:JSON.stringify({
    provider:{slug:slugify(slug),provider_kind:providerKind,display_name:displayName.trim(),summary:summary.trim()||null,description:description.trim()||null,public_phone_e164:phone.trim()||null,public_email:email.trim()||null},
    location:{slug:"main",name:locationName.trim(),address_line:address.trim(),area:area.trim()||null,district:"Kampala",region:"Central Region",country_code:"UG",timezone:"Africa/Kampala",is_primary:true},
    offering:{slug:slugify(offeringTitle),title:offeringTitle.trim(),offering_kind:"appointment",summary:offeringSummary.trim()||null,description:offeringDescription.trim()||null,delivery_mode:deliveryMode,duration_minutes:Number(duration),price_ugx:amount,is_free:isFree,requires_booking:true,booking_confirmation_mode:"provider_approval"},
    availability
   })});
   const body=await response.json().catch(()=>null);if(!response.ok)throw new Error(body?.error?.message||"We couldn't save your provider workspace.");
   const id=body?.data?.provider?.id;if(!id)throw new Error("The provider was created but its workspace address was not returned.");
   router.push("/services/manage/"+id);router.refresh();
  }catch(reason){setError(reason instanceof Error?reason.message:"Please try again.");}
  finally{setBusy(false);}
 }
 return <form className="provider-setup" onSubmit={submit} onChange={()=>{requestKey.current=null;}}>
  <div className="provider-setup-card"><p className="eyebrow">STEP 01 · PROVIDER PROFILE</p><h2>Tell customers who they are booking.</h2><p className="provider-setup-intro">Create one profile for yourself or your organisation. Your profile is reviewed before appointments can be published.</p>
   <div className="provider-kind-row"><label className="provider-kind-choice"><input type="radio" name="provider-kind" value="individual" checked={providerKind==="individual"} onChange={()=>setProviderKind("individual")}/> Independent provider</label><label className="provider-kind-choice"><input type="radio" name="provider-kind" value="organisation" checked={providerKind==="organisation"} onChange={()=>setProviderKind("organisation")}/> Organisation or studio</label></div>
   <div className="provider-form-grid" style={{marginTop:16}}>
    <label>Public provider name<input required minLength={2} maxLength={120} value={displayName} onChange={event=>{setDisplayName(event.target.value);if(!slugEdited)setSlug(slugify(event.target.value));}} placeholder="Your name or organisation"/></label>
    <label>Provider address<input required minLength={3} maxLength={50} value={slug} onChange={event=>{setSlugEdited(true);setSlug(event.target.value);}} placeholder="your-provider-name"/></label>
    <label>Public phone (optional)<input type="tel" value={phone} onChange={event=>setPhone(event.target.value)} placeholder="+256…"/></label>
    <label>Public email (optional)<input type="email" value={email} onChange={event=>setEmail(event.target.value)} placeholder="hello@example.ug"/></label>
    <label className="provider-form-wide">Short introduction<input maxLength={240} value={summary} onChange={event=>setSummary(event.target.value)} placeholder="What should customers know about your service?"/></label>
    <label className="provider-form-wide">About the provider<textarea maxLength={4000} value={description} onChange={event=>setDescription(event.target.value)} placeholder="Describe your experience, approach and services."/></label>
   </div>
  </div>
  <div className="provider-setup-card"><p className="eyebrow">STEP 02 · LOCATION</p><h2>Your Kampala location.</h2>
   <div className="provider-form-grid"><label>Location name<input required value={locationName} onChange={event=>setLocationName(event.target.value)}/></label><label>Area or neighbourhood<input value={area} onChange={event=>setArea(event.target.value)} placeholder="e.g. Ntinda"/></label><label className="provider-form-wide">Street address or directions<input required minLength={3} maxLength={300} value={address} onChange={event=>setAddress(event.target.value)} placeholder="Building, road and nearby landmark"/></label></div>
   <p className="care-muted">Services & Experiences is launching in Kampala first. The location is recorded in Africa/Kampala time.</p>
  </div>
  <div className="provider-setup-card"><p className="eyebrow">STEP 03 · FIRST APPOINTMENT</p><h2>What can customers book?</h2>
   <div className="provider-form-grid">
    <label>Appointment title<input required minLength={2} maxLength={140} value={offeringTitle} onChange={event=>setOfferingTitle(event.target.value)} placeholder="e.g. Personal care consultation"/></label>
    <label>Delivery mode<select value={deliveryMode} onChange={event=>setDeliveryMode(event.target.value)}><option value="in_person">In person</option><option value="phone">Phone</option><option value="chat">Chat</option><option value="voice">Voice</option><option value="video">Video</option></select></label>
    <label>Appointment length<select value={duration} onChange={event=>setDuration(event.target.value)}>{[15,30,45,60,90,120].map(value=><option key={value} value={value}>{value} minutes</option>)}</select></label>
    <label>Price type<select value={priceMode} onChange={event=>setPriceMode(event.target.value)}><option value="paid">Paid appointment</option><option value="free">Free appointment</option></select></label>
    {priceMode==="paid"&&<label>Price in UGX<input type="number" min={1000} step={500} required value={price} onChange={event=>setPrice(event.target.value)}/></label>}
    <label className="provider-form-wide">Short description<input maxLength={240} value={offeringSummary} onChange={event=>setOfferingSummary(event.target.value)} placeholder="A clear one-line description"/></label>
    <label className="provider-form-wide">What customers can expect<textarea maxLength={4000} value={offeringDescription} onChange={event=>setOfferingDescription(event.target.value)} placeholder="Explain what happens during this appointment."/></label>
   </div>
  </div>
  <div className="provider-setup-card"><p className="eyebrow">STEP 04 · WEEKLY HOURS</p><h2>When can customers book you?</h2><p className="provider-setup-intro">Select your working days and set local opening and closing times. You can adjust this schedule later.</p>
   <div className="provider-day-grid">{days.map(day=><div className="provider-day-row" key={day.weekday}><label><input type="checkbox" checked={day.enabled} onChange={event=>changeDay(day.weekday,{enabled:event.target.checked})}/>{day.label}</label><input type="time" aria-label={day.label+" opening time"} value={day.start} disabled={!day.enabled} onChange={event=>changeDay(day.weekday,{start:event.target.value})}/><input type="time" aria-label={day.label+" closing time"} value={day.end} disabled={!day.enabled} onChange={event=>changeDay(day.weekday,{end:event.target.value})}/></div>)}</div>
  </div>
  <p className="care-muted">Your profile, first service and weekly availability are submitted together. The service remains unpublished while your provider profile is under review.</p>
  {error&&<p className="form-error" role="alert">{error}</p>}<Button type="submit" loading={busy} loadingLabel="Creating provider workspace">Create provider workspace</Button>
 </form>;
}

type AvailabilityRule={id:string;weekday:number;start_minute:number;end_minute:number;slot_interval_minutes:number};
type ScheduleDay={weekday:number;label:string;enabled:boolean;start:string;end:string};
export function ServiceAvailabilityEditor({offeringId,initialRules}:{offeringId:string;initialRules:AvailabilityRule[]}){
 const router=useRouter();
 const [days,setDays]=useState<ScheduleDay[]>(()=>weekDays.map(({weekday,label})=>{const rule=initialRules.find(item=>item.weekday===weekday);return {weekday,label,enabled:Boolean(rule),start:rule?timeValue(rule.start_minute):"09:00",end:rule?timeValue(rule.end_minute):"17:00"};}));
 const [busy,setBusy]=useState(false);const [error,setError]=useState("");const [notice,setNotice]=useState("");
 function update(weekday:number,patch:Partial<ScheduleDay>){setDays(current=>current.map(day=>day.weekday===weekday?{...day,...patch}:day));}
 async function save(){
  setBusy(true);setError("");setNotice("");
  const rules=days.filter(day=>day.enabled).map(day=>({weekday:day.weekday,start_minute:minute(day.start),end_minute:minute(day.end),slot_interval_minutes:15}));
  if(!rules.length){setBusy(false);setError("Add at least one day of availability.");return;}
  if(rules.some(rule=>rule.end_minute<=rule.start_minute)){setBusy(false);setError("Each closing time must be later than its opening time.");return;}
  try{const response=await fetch("/api/backend/v1/service-offerings/"+encodeURIComponent(offeringId)+"/availability",{method:"PUT",headers:{"content-type":"application/json"},body:JSON.stringify({member_user_id:null,rules})});const body=await response.json().catch(()=>null);if(!response.ok)throw new Error(body?.error?.message||"We couldn't save your schedule.");setNotice("Weekly availability saved.");router.refresh();}
  catch(reason){setError(reason instanceof Error?reason.message:"Please try again.");}finally{setBusy(false);}
 }
 return <div className="provider-schedule"><h4>Weekly appointment hours</h4><div className="provider-schedule-grid">{days.map(day=><div className="provider-schedule-day" key={day.weekday}><label><input type="checkbox" checked={day.enabled} onChange={event=>update(day.weekday,{enabled:event.target.checked})}/>{day.label}</label><input type="time" aria-label={day.label+" opening time"} value={day.start} disabled={!day.enabled} onChange={event=>update(day.weekday,{start:event.target.value})}/><input type="time" aria-label={day.label+" closing time"} value={day.end} disabled={!day.enabled} onChange={event=>update(day.weekday,{end:event.target.value})}/></div>)}</div>{error&&<p className="form-error" role="alert">{error}</p>}{notice&&<p className="form-notice" role="status">{notice}</p>}<div className="provider-action-buttons" style={{marginTop:12}}><Button type="button" variant="outline" loading={busy} loadingLabel="Saving hours" onClick={save}>Save hours</Button></div></div>;
}

type ProviderAppointmentStatus="requested"|"confirmed"|"checked_in"|"in_progress"|"completed"|"cancelled"|"declined"|"no_show";
export function ProviderAppointmentActions({reservationId,status,version,scheduledEnd}:{reservationId:string;status:ProviderAppointmentStatus;version:number;scheduledEnd:string}){
 const router=useRouter();const [busy,setBusy]=useState(false);const [error,setError]=useState("");const overdue=Date.now()>=new Date(scheduledEnd).getTime();
 const actions: {label:string;next:string}[]=status==="requested"?[{label:"Confirm",next:"confirmed"},{label:"Decline",next:"declined"}]:status==="confirmed"?[{label:"Check in",next:"checked_in"},{label:"Cancel",next:"cancelled"},...(overdue?[{label:"Mark no-show",next:"no_show"}]:[])]:status==="checked_in"?[{label:"Start service",next:"in_progress"}]:status==="in_progress"?[{label:"Complete service",next:"completed"}]:[];
 async function update(next:string){
  setBusy(true);setError("");
  try{const response=await fetch("/api/backend/v1/service-appointments/"+encodeURIComponent(reservationId)+"/status",{method:"PATCH",headers:{"content-type":"application/json"},body:JSON.stringify({status:next,expected_version:version,cancel_reason_code:next==="cancelled"?"provider_unavailable":null})});const body=await response.json().catch(()=>null);if(!response.ok)throw new Error(body?.error?.message||"This appointment changed. Refresh and try again.");router.refresh();}
  catch(reason){setError(reason instanceof Error?reason.message:"Please try again.");}finally{setBusy(false);}
 }
 if(!actions.length)return null;
 return <div className="provider-action-buttons">{actions.map(action=><Button key={action.next} type="button" size="sm" variant="outline" disabled={busy} onClick={()=>void update(action.next)}>{action.label}</Button>)}{error&&<p className="form-error" role="alert">{error}</p>}</div>;
}

type Slot={slot_start:string;slot_end:string};
function kampalaDate(){const parts=new Intl.DateTimeFormat("en-CA",{timeZone:"Africa/Kampala",year:"numeric",month:"2-digit",day:"2-digit"}).formatToParts(new Date());const get=(type:string)=>parts.find(part=>part.type===type)?.value||"";return get("year")+"-"+get("month")+"-"+get("day");}
function slotLabel(value:string){return new Intl.DateTimeFormat("en-UG",{weekday:"short",day:"numeric",month:"short",hour:"numeric",minute:"2-digit",timeZone:"Africa/Kampala"}).format(new Date(value));}
export function CustomerAppointmentActions({reservationId,offeringId,status,version}:{reservationId:string;offeringId:string;status:string;version:number}){
 const router=useRouter();const rescheduleKey=useRef<string|null>(null);const [showReschedule,setShowReschedule]=useState(false);const [date,setDate]=useState(kampalaDate);const [slots,setSlots]=useState<Slot[]>([]);const [selected,setSelected]=useState("");
 const [loadingSlots,setLoadingSlots]=useState(false);const [busy,setBusy]=useState(false);const [error,setError]=useState("");const [notice,setNotice]=useState("");
 useEffect(()=>{
  if(!showReschedule)return;let active=true;rescheduleKey.current=null;setLoadingSlots(true);setSlots([]);setSelected("");setError("");
  const query=new URLSearchParams({from:date,to:date});
  fetch("/api/backend/v1/service-offerings/"+encodeURIComponent(offeringId)+"/slots?"+query.toString())
   .then(async response=>{const body=await response.json().catch(()=>null);if(!response.ok)throw new Error(body?.error?.message||"Availability could not be loaded.");return (body?.data||[]) as Slot[];})
   .then(value=>{if(active)setSlots(value);}).catch(reason=>{if(active)setError(reason instanceof Error?reason.message:"Availability could not be loaded.");}).finally(()=>{if(active)setLoadingSlots(false);});
  return ()=>{active=false;};
 },[showReschedule,date,offeringId]);
 useEffect(()=>{rescheduleKey.current=null;},[selected]);
 async function cancel(){
  setBusy(true);setError("");setNotice("");
  try{const response=await fetch("/api/backend/v1/service-appointments/"+encodeURIComponent(reservationId)+"/status",{method:"PATCH",headers:{"content-type":"application/json"},body:JSON.stringify({status:"cancelled",expected_version:version,cancel_reason_code:"customer_cancelled"})});const body=await response.json().catch(()=>null);if(!response.ok)throw new Error(body?.error?.message||"We couldn't cancel this appointment.");setNotice("Your appointment has been cancelled.");router.refresh();}
  catch(reason){setError(reason instanceof Error?reason.message:"Please try again.");}finally{setBusy(false);}
 }
 async function reschedule(){
  if(!selected)return;setBusy(true);setError("");setNotice("");
  try{const response=await fetch("/api/backend/v1/service-appointments/"+encodeURIComponent(reservationId)+"/reschedule",{method:"POST",headers:{"content-type":"application/json","idempotency-key":rescheduleKey.current??(rescheduleKey.current=crypto.randomUUID())},body:JSON.stringify({scheduled_start:selected,expected_version:version})});const body=await response.json().catch(()=>null);if(!response.ok)throw new Error(body?.error?.message||"That time is no longer available. Choose another.");rescheduleKey.current=null;setNotice("Your appointment time has been updated.");setShowReschedule(false);router.refresh();}
  catch(reason){setError(reason instanceof Error?reason.message:"Please try again.");}finally{setBusy(false);}
 }
 if(!["requested","confirmed"].includes(status))return null;
 return <div className="provider-action-buttons">{status==="confirmed"&&<Button type="button" variant="outline" size="sm" onClick={()=>setShowReschedule(value=>!value)}>{showReschedule?"Close":"Change time"}</Button>}<Button type="button" variant="outline" size="sm" disabled={busy} onClick={()=>void cancel()}>Cancel appointment</Button>
  {showReschedule&&<div className="booking-panel" style={{width:"100%"}}><label className="booking-label">Choose another date<input type="date" min={kampalaDate()} value={date} onChange={event=>setDate(event.target.value)}/></label>{loadingSlots?<p className="care-muted">Checking available times…</p>:slots.length?<div className="slot-grid">{slots.map(slot=><button type="button" key={slot.slot_start} className={"slot-choice"+(selected===slot.slot_start?" selected":"")} aria-pressed={selected===slot.slot_start} onClick={()=>setSelected(slot.slot_start)}>{slotLabel(slot.slot_start)}</button>)}</div>:!error&&<p className="care-muted">No available times on this date.</p>}<Button type="button" size="sm" disabled={!selected||busy||loadingSlots} loading={busy} loadingLabel="Changing time" onClick={()=>void reschedule()}>Confirm new time</Button></div>}
  {error&&<p className="form-error" role="alert">{error}</p>}{notice&&<p className="form-notice" role="status">{notice}</p>}
 </div>;
}

export type ProviderProfile={
 provider:{id:string;slug:string;display_name:string;provider_kind:string;status:string;summary?:string|null;description?:string|null;public_phone_e164?:string|null;public_email?:string|null};
 locations:{id:string;name:string;address_line:string;area?:string|null;district?:string|null;timezone:string;is_primary:boolean}[];
 offerings:{id:string;slug:string;title:string;offering_kind:string;summary?:string|null;description?:string|null;delivery_mode:string;duration_minutes:number;price_ugx:number;is_free:boolean;requires_booking:boolean;booking_confirmation_mode:string;publication_status:string;location_id?:string|null}[];
};
export type ServiceAppointment={id:string;booking_number:string;provider_id:string;provider_name:string;offering_id:string;offering_title:string;location_id:string;location_name:string;address_line:string;area?:string|null;scheduled_start:string;scheduled_end:string;status:string;price_ugx:number;is_free:boolean;version:number;customer_display_name?:string|null};
export type WorkspaceAvailabilityRule={id:string;offering_id:string;member_user_id:string;weekday:number;start_minute:number;end_minute:number;slot_interval_minutes:number};
export function ServiceProviderWorkspace({profile,appointments,availability}:{profile:ProviderProfile;appointments:ServiceAppointment[]|null;availability:Record<string,WorkspaceAvailabilityRule[]>}){
 const router=useRouter();const [publishing,setPublishing]=useState<string|null>(null);const [error,setError]=useState("");const provider=profile.provider;
 async function changePublication(offeringId:string,status:string){
  setPublishing(offeringId);setError("");
  try{const response=await fetch("/api/backend/v1/service-offerings/"+encodeURIComponent(offeringId),{method:"PATCH",headers:{"content-type":"application/json"},body:JSON.stringify({publication_status:status})});const body=await response.json().catch(()=>null);if(!response.ok)throw new Error(body?.error?.message||"We couldn't update the listing.");router.refresh();}
  catch(reason){setError(reason instanceof Error?reason.message:"Please try again.");}finally{setPublishing(null);}
 }
 const upcoming=(appointments??[]).filter(item=>["requested","confirmed"].includes(item.status));
 return <>
  <div className="account-welcome"><div><p className="eyebrow">PROVIDER WORKSPACE · {provider.provider_kind.replaceAll("_"," ")}</p><h1>{provider.display_name}</h1><p>{provider.summary||"Your services, schedule and customer appointments."}</p></div><span className="provider-status">{provider.status.replaceAll("_"," ")}</span></div>
  {provider.status!=="approved"&&<div className="soft-empty" style={{marginTop:18}}><span><CalendarDays size={20}/></span><div><strong>Your provider profile is under review.</strong><p>You can prepare your services and availability. Listings remain unpublished until the provider is approved.</p></div></div>}
  <div className="stat-grid"><article><span>UPCOMING</span><strong>{upcoming.length}</strong><small>Requested or confirmed</small></article><article><span>ALL BOOKINGS</span><strong>{appointments?.length??"—"}</strong><small>Across your services</small></article><article><span>SERVICES</span><strong>{profile.offerings.length}</strong><small>Including drafts</small></article><article><span>LOCATIONS</span><strong>{profile.locations.length}</strong><small>Active provider locations</small></article></div>
  <section className="account-orders"><div className="section-heading"><div><p className="eyebrow">YOUR OFFERINGS</p><h2>Services customers can book</h2></div><Link className="text-link" href="/services">View directory</Link></div>
   {profile.offerings.length?profile.offerings.map(offering=><article className="provider-offering-row" key={offering.id}><div className="provider-offering-head"><div><span className="eyebrow">{offering.offering_kind.replaceAll("_"," ")} · {offering.duration_minutes} minutes · {money(offering.price_ugx,offering.is_free)}</span><h3>{offering.title}</h3><p>{offering.summary||offering.description||"Appointment service"}</p></div><div className="provider-action-buttons"><span className="provider-status">{offering.publication_status.replaceAll("_"," ")}</span>{provider.status==="approved"&&<Button type="button" size="sm" variant="outline" disabled={publishing===offering.id} loading={publishing===offering.id} onClick={()=>void changePublication(offering.id,offering.publication_status==="published"?"paused":"published")}>{offering.publication_status==="published"?"Pause listing":"Publish listing"}</Button>}</div></div>{offering.offering_kind==="appointment"&&<ServiceAvailabilityEditor offeringId={offering.id} initialRules={availability[offering.id]||[]}/>}</article>):<div className="soft-empty"><span><CalendarDays size={20}/></span><div><strong>Your first appointment offering is being prepared.</strong><p>Complete setup to give customers a service they can book.</p></div></div>}
   {error&&<p className="form-error" role="alert">{error}</p>}
  </section>
  <section className="account-orders"><div className="section-heading"><div><p className="eyebrow">CUSTOMER BOOKINGS</p><h2>Appointment schedule</h2></div></div>
   {appointments===null?<div className="soft-empty" role="alert"><strong>Appointments could not be loaded.</strong><p>Refresh this workspace to reconnect. Existing bookings have not been changed.</p></div>:appointments.length?<div className="booking-list">{appointments.map(item=><article className="booking-row" key={item.id}><div><span className="order-number">{item.booking_number}</span><h3>{item.offering_title}</h3><p className="provider-customer-name">{item.customer_display_name||"Customer"}</p><small>{dateLabel(item.scheduled_start)}</small><p className="provider-appointment-location">{item.location_name} · {item.address_line}</p></div><div className="booking-status-block"><span className="status-pill">{item.status.replaceAll("_"," ")}</span><strong>{money(item.price_ugx,item.is_free)}</strong></div><ProviderAppointmentActions reservationId={item.id} status={item.status as ProviderAppointmentStatus} version={item.version} scheduledEnd={item.scheduled_end}/></article>)}</div>:<div className="soft-empty"><span><CalendarDays size={20}/></span><div><strong>No customer bookings yet.</strong><p>Requested and confirmed appointments will appear here once your service is published.</p></div></div>}
  </section>
 </>;
}
