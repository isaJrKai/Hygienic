import "server-only";
import {createServerClient} from "@supabase/ssr";
import {cookies} from "next/headers";
export async function createClient(){
 const url=process.env.NEXT_PUBLIC_SUPABASE_URL;const key=process.env.NEXT_PUBLIC_SUPABASE_PUBLISHABLE_KEY;
 if(!url||!key)throw new Error("Hygienic sign-in is not configured yet.");
 const jar=await cookies();
 return createServerClient(url,key,{cookies:{
  getAll(){return jar.getAll();},
  setAll(values){
   try{values.forEach(({name,value,options})=>jar.set(name,value,options));}
   catch{/* Server Components cannot mutate cookies; proxy.ts refreshes the session. */}
  }
 }});
}