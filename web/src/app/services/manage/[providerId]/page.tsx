import type {Metadata} from "next";
import Link from "next/link";
import {notFound,redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {privateApi} from "@/lib/private-api";
import {ServiceProviderWorkspace,type ProviderProfile,type ServiceAppointment,type WorkspaceAvailabilityRule} from "@/components/service-workspaces";
export const metadata:Metadata={title:"Manage provider appointments"};
export const dynamic="force-dynamic";
type Props={params:Promise<{providerId:string}>};
export default async function ProviderWorkspacePage({params}:Props){
 const {providerId}=await params;const supabase=await createClient();const {data}=await supabase.auth.getClaims();
 if(!data?.claims)redirect("/sign-in?next="+encodeURIComponent("/services/manage/"+providerId));
 const profile=await privateApi<ProviderProfile>("/v1/service-providers/"+encodeURIComponent(providerId)+"/workspace");if(!profile)notFound();
 const appointments=await privateApi<ServiceAppointment[]>("/v1/service-providers/"+encodeURIComponent(providerId)+"/appointments")??[];
 const entries=await Promise.all(profile.offerings.filter(item=>item.offering_kind==="appointment").map(async item=>[item.id,await privateApi<WorkspaceAvailabilityRule[]>("/v1/service-offerings/"+encodeURIComponent(item.id)+"/availability")??[]] as const));
 return <div className="shell page-shell account-page"><div className="breadcrumbs"><Link href="/services">Services</Link><span>/</span><Link href="/services/manage">Provider workspace</Link><span>/</span><span>{profile.provider.display_name}</span></div><ServiceProviderWorkspace profile={profile} appointments={appointments} availability={Object.fromEntries(entries)}/></div>;
}
