"use client";
import {useRouter} from "next/navigation";
import {createClient} from "@/lib/supabase/client";
export function SignOut(){const router=useRouter();async function signOut(){const supabase=createClient();await supabase.auth.signOut();router.replace("/");router.refresh();}return <button className="button button-quiet" type="button" onClick={signOut}>Sign out</button>;}