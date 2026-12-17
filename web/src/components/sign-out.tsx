"use client";
import {useRouter} from "next/navigation";
import {createClient} from "@/lib/supabase/client";
import {Button} from "@/components/ui/button";
export function SignOut(){const router=useRouter();async function signOut(){const supabase=createClient();await supabase.auth.signOut();router.replace("/");router.refresh();}return <Button variant="quiet" size="sm" type="button" onClick={signOut}>Sign out</Button>;}