import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {privateApi} from "@/lib/private-api";
import {CustomerAppointmentActions} from "@/components/service-workspaces";
import {EmptyState} from "@/components/ui/empty-state";
import {CalendarDays} from "lucide-react";
export const metadata:Metadata={title:"Your service appointments"};
export const dynamic="force-dynamic";
type Appointment={id:string;booking_number:string;provider_id:string;provider_name:string;offering_id:string;offering_title:string;location_name:string;address_line:string;area?:string|null;scheduled_start:string;scheduled_end:string;status:string;price_ugx:number;is_free:boolean;version:number};
function formatDate(value:string){return new Intl.DateTimeFormat("en-UG",{weekday:"long",day:"numeric",month:"long",year:"numeric",hour:"numeric",minute:"2-digit",timeZone:"Africa/Kampala"}).format(new Date(value));}
export default async function MyServiceAppointments(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Faccount%2Fappointments");
 const appointments=await privateApi<Appointment[]>("/v1/me/service-appointments");
 return <div className="shell page-shell account-page"><div className="breadcrumbs"><Link href="/account">Account</Link><span>/</span><span>Service appointments</span></div>
  <div className="account-welcome"><div><p className="eyebrow">YOUR SERVICES & EXPERIENCES</p><h1>Appointments.</h1><p>Your booking details, changes and provider updates in one place.</p></div><Link className="text-link" href="/services">Find another service</Link></div>
  {appointments===null?<div className="soft-empty" role="alert"><strong>Your appointments could not be loaded.</strong><p>Refresh this page to reconnect. This does not mean your booking history is empty.</p></div>:appointments.length?<div className="booking-list">{appointments.map(item=><article className="booking-row" key={item.id}><div><span className="order-number">{item.booking_number}</span><h3>{item.offering_title}</h3><p>{item.provider_name}</p><small>{formatDate(item.scheduled_start)}</small><p className="provider-appointment-location">{item.location_name} · {item.address_line}{item.area?", "+item.area:""}</p></div><div className="booking-status-block"><span className="status-pill">{item.status.replaceAll("_"," ")}</span><strong>{item.is_free?"Free":"UGX "+item.price_ugx.toLocaleString("en-UG")}</strong></div><CustomerAppointmentActions reservationId={item.id} offeringId={item.offering_id} status={item.status} version={item.version}/></article>)}</div>:<EmptyState className="catalogue-empty" icon={<CalendarDays size={28}/>} title="No service appointments yet." description="When you book a Kampala service, the request and confirmed appointment will appear here." action={{label:"Explore services",href:"/services"}}/>}
 </div>;
}
