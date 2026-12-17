import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {privateApi} from "@/lib/private-api";
import {formatUGX} from "@/lib/format";
import {SpecialistServiceForm} from "@/components/specialist-service-form";
import {SpecialistBookingActions} from "@/components/specialist-booking-actions";
import {AvailabilityForm} from "@/components/availability-form";
export const metadata:Metadata={title:"Specialist workspace"};
export const dynamic="force-dynamic";
type Dashboard={specialist_id:string;display_name:string;status:string;upcoming_bookings:number;active_consultations:number;completed_consultations:number;average_rating:number;payable_balance_ugx:number};
type Booking={id:string;booking_number:string;specialist_name:string;service_title:string;mode:string;status:string;scheduled_start?:string|null;price_ugx:number;version:number};
type AvailabilityRule={id:string;weekday:number;start_minute:number;end_minute:number};
export default async function SpecialistDashboard(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Fspecialist%2Fdashboard");
 const [profile,bookings,availability]=await Promise.all([privateApi<Dashboard>("/v1/specialist"),privateApi<Booking[]>("/v1/bookings?limit=50&offset=0"),privateApi<AvailabilityRule[]>("/v1/specialist/availability")]);
 if(!profile)return <div className="shell page-shell"><div className="catalogue-empty"><div className="empty-orbit">✿</div><div><h3>No specialist profile is linked to this account.</h3><p>Submit an application to join the Hygienic specialist network.</p><Link href="/specialists/apply" className="button button-primary">Apply as a specialist</Link></div></div></div>;
 return <div className="shell page-shell account-page"><div className="account-welcome"><div><p className="eyebrow">SPECIALIST WORKSPACE</p><h1>{profile.display_name}</h1><p>Professional profile · <span className="scope-label">{profile.status.replaceAll("_"," ")}</span></p></div><Link href="/specialists" className="button button-outline">Public directory</Link></div>
 {profile.status!=="approved"&&<div className="soft-empty"><span>◷</span><div><strong>Your specialist profile is being reviewed.</strong><p>You cannot publish public services or accept appointments until approval is complete.</p></div></div>}
 <div className="stat-grid"><article><span>UPCOMING</span><strong>{profile.upcoming_bookings}</strong><small>Scheduled appointments</small></article><article><span>ACTIVE</span><strong>{profile.active_consultations}</strong><small>Ongoing consultations</small></article><article><span>COMPLETED</span><strong>{profile.completed_consultations}</strong><small>Completed consultations</small></article><article><span>RATING</span><strong>{profile.average_rating.toFixed(1)}</strong><small>Published feedback</small></article></div>
 {profile.status==="approved"&&<><AvailabilityForm initialRules={availability||[]}/><SpecialistServiceForm/></>}
 <section className="account-orders"><div className="section-heading"><div><p className="eyebrow">YOUR APPOINTMENTS</p><h2>Consultation schedule</h2></div></div>
 {bookings?.length?<div className="booking-list">{bookings.map(b=><article className="booking-row" key={b.id}><div><span className="order-number">{b.booking_number}</span><h3>{b.service_title}</h3><p>{b.mode.replaceAll("_"," ")}</p><small>{b.scheduled_start?new Date(b.scheduled_start).toLocaleString("en-UG",{dateStyle:"medium",timeStyle:"short",timeZone:"Africa/Kampala"}):"Time to be confirmed"}</small></div><div className="booking-status-block"><span className="status-pill">{b.status.replaceAll("_"," ")}</span><strong>{formatUGX(b.price_ugx)}</strong></div><SpecialistBookingActions bookingId={b.id} status={b.status} version={b.version}/></article>)}</div>:<div className="soft-empty"><span>♡</span><div><strong>No appointments yet.</strong><p>New bookings will appear here once your services are available.</p></div></div>}</section>
 </div>;
}