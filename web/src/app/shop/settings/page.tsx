import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {PayoutDestinationForm} from "@/components/payout-destination-form";
import {WorkspaceNavigation} from "@/components/workspace-navigation";
export const metadata:Metadata={title:"Shop settings"};
export default async function ShopSettings(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Fshop%2Fsettings");
 return <div className="shell page-shell workspace-layout"><WorkspaceNavigation area="shop" active="settings"/><div className="workspace-main form-page"><div className="breadcrumbs"><Link href="/shop/dashboard">Shop workspace</Link><span>/</span><span>Settings</span></div>
 <div className="form-page-intro"><p className="eyebrow">BUSINESS SETTINGS</p><h1>Keep your shop details current.</h1><p>Manage important payout instructions without bypassing the review process.</p></div><PayoutDestinationForm/></div></div>;
}