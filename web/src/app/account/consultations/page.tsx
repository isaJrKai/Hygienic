import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {privateApi} from "@/lib/private-api";
export const metadata:Metadata={title:"Your consultations"};
export const dynamic="force-dynamic";
type Booking={id:string;booking_number:string;specialist_id:string;specialist_name:string;service_title:string;mode:string;status:string;scheduled_start?:string|null;scheduled_end?:string|null;price_ugx:number;version:number};
export default async function MyConsultations(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Faccount%2Fconsultations");
 const bookings=await privateApi<Booking[]>("/v1/bookings?limit=50&offset=0");
 return <div className="shell page-shell"><div className="breadcrumbs"><Link href="/account">Account</Link><span>/</span><span>Consultations</span></div><div className="discover-heading"><div><p className="eyebrow">YOUR PRIVATE CARE</p><h1>Consultations.</h1><p>Appointments and messages, kept together.</p></div></div>
 {bookings?.length?<div className="booking-list">{bookings.map(b=><article className="booking-row" key={b.id}><div><span className="order-number">{b.booking_number}</span><h3>{b.service_title}</h3><p>{b.specialist_name} · {b.mode.replaceAll("_"," ")}</p><small>{b.scheduled_start?new Date(b.scheduled_start).toLocaleString("en-UG",{dateStyle:"medium",timeStyle:"short",timeZone:"Africa/Kampala"}):"Time to be confirmed"}</small></div><span className="status-pill">{b.status.replaceAll("_"," ")}</span><Link className="text-link" href={"/account/consultations/"+b.id}>Open conversation ↗</Link></article>)}</div>:<div className="catalogue-empty"><div className="empty-orbit">♡</div><div><h3>No appointments yet.</h3><p>When you book a specialist, the appointment and private conversation will appear here.</p><Link href="/specialists" className="button button-primary">Find a specialist</Link></div></div>}</div>;
}