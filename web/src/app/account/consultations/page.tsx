import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {privateApi} from "@/lib/private-api";
import {CalendarDays,MessageCircle} from "lucide-react";
import {EmptyState} from "@/components/ui/empty-state";
export const metadata:Metadata={title:"Your consultations"};
export const dynamic="force-dynamic";
type Booking={id:string;booking_number:string;specialist_id:string;specialist_name:string;service_title:string;mode:string;status:string;scheduled_start?:string|null;scheduled_end?:string|null;price_ugx:number;version:number};
export default async function MyConsultations(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Faccount%2Fconsultations");
 const bookings=await privateApi<Booking[]>("/v1/bookings?limit=50&offset=0");
 return <div className="shell page-shell"><div className="breadcrumbs"><Link href="/account">Account</Link><span>/</span><span>Consultations</span></div><div className="discover-heading"><div><p className="eyebrow">PRIVATE APPOINTMENTS</p><h1>Your consultations.</h1><p>Review appointments and continue private conversations with specialists.</p></div></div>
 {bookings?.length?<div className="booking-list">{bookings.map(b=><article className="booking-row" key={b.id}><div><span className="order-number">{b.booking_number}</span><h3>{b.service_title}</h3><p>{b.specialist_name} · {b.mode.replaceAll("_"," ")}</p><small>{b.scheduled_start?new Date(b.scheduled_start).toLocaleString("en-UG",{dateStyle:"medium",timeStyle:"short",timeZone:"Africa/Kampala"}):"Time to be confirmed"}</small></div><span className="status-pill">{b.status.replaceAll("_"," ")}</span><Link className="text-link" href={"/account/consultations/"+b.id}>Open conversation</Link></article>)}</div>:<EmptyState className="catalogue-empty" icon={<CalendarDays size={28}/>} title="No appointments yet." description="When you book a specialist, the appointment and private conversation will appear here." action={{label:"Find a specialist",href:"/specialists"}}/>}</div>;
}