import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {privateApi} from "@/lib/private-api";
import {CalendarDays,MapPin} from "lucide-react";
import {EmptyState} from "@/components/ui/empty-state";
import {ButtonLink} from "@/components/ui/button";
import {ServiceAppointmentActions} from "@/components/service-appointment-actions";

export const metadata:Metadata={title:"Your service appointments"};
export const dynamic="force-dynamic";

type Appointment={
 id:string;
 booking_number:string;
 provider_id:string;
 provider_name:string;
 offering_id:string;
 offering_title:string;
 location_id:string;
 location_name:string;
 address_line:string;
 area?:string|null;
 scheduled_start:string;
 scheduled_end:string;
 status:string;
 price_ugx:number;
 is_free:boolean;
 version:number;
};

function formatWhen(value:string){
 return new Date(value).toLocaleString("en-UG",{
  weekday:"short",day:"numeric",month:"short",year:"numeric",
  hour:"numeric",minute:"2-digit",timeZone:"Africa/Kampala"
 });
}

export default async function MyServiceAppointments(){
 const supabase=await createClient();
 const {data}=await supabase.auth.getClaims();
 if(!data?.claims)redirect("/sign-in?next=%2Faccount%2Fappointments");
 const appointments=await privateApi<Appointment[]>("/v1/me/service-appointments");
 return <div className="shell page-shell">
  <div className="breadcrumbs"><Link href="/account">Account</Link><span>/</span><span>Appointments</span></div>
  <div className="discover-heading">
   <div>
    <p className="eyebrow">YOUR SERVICES</p>
    <h1>Appointments.</h1>
    <p>Keep track of your local service bookings.</p>
   </div>
   <ButtonLink href="/services" variant="outline">Find a service</ButtonLink>
  </div>
  {appointments?.length?<div className="booking-list">
   {appointments.map(item=><article className="booking-row" key={item.id}>
    <div>
     <span className="order-number">{item.booking_number}</span>
     <h3>{item.offering_title}</h3>
     <p>{item.provider_name}</p>
     <small>{formatWhen(item.scheduled_start)}</small>
     <p className="care-muted"><MapPin size={12} aria-hidden="true"/> {item.location_name}, {item.area||"Kampala"} · {item.address_line}</p>
    </div>
    <div className="booking-status-block">
     <span className="status-pill">{item.status.replaceAll("_"," ")}</span>
     <strong>{item.is_free?"Free":"UGX "+item.price_ugx.toLocaleString("en-UG")}</strong>
    </div>
    <ServiceAppointmentActions appointmentId={item.id} status={item.status} version={item.version}/>
   </article>)}
  </div>:<EmptyState className="catalogue-empty" icon={<CalendarDays size={28}/>} title="No service appointments yet." description="When you book a local service, its time and provider will appear here." action={{label:"Browse Kampala services",href:"/services"}}/>}
 </div>;
}
