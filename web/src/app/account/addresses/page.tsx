import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {privateApi} from "@/lib/private-api";
import {formatUGX} from "@/lib/format";
import {AddressManager} from "@/components/address-manager";
export const metadata:Metadata={title:"Saved addresses"};
export const dynamic="force-dynamic";
type Address={id:string;zone_id:string;label:string;recipient_name:string;recipient_phone_e164:string;landmark:string;street_detail?:string|null;is_default:boolean;zone_name:string;division:string;fee_ugx:number;cod_allowed:boolean};
type Zone={id:string;name:string;division:string;fee_ugx:number;cod_allowed:boolean};
export default async function AddressesPage(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Faccount%2Faddresses");
 const [addresses,zones]=await Promise.all([privateApi<Address[]>("/v1/addresses"),privateApi<Zone[]>("/v1/delivery-zones")]);
 return <div className="shell page-shell"><div className="breadcrumbs"><Link href="/account">Account</Link><span>/</span><span>Saved addresses</span></div><div className="discover-heading"><div><p className="eyebrow">YOUR DELIVERY DETAILS</p><h1>Saved addresses.</h1><p>Your address information is private to your account.</p></div></div><AddressManager initialAddresses={addresses||[]} zones={zones||[]}/></div>;
}