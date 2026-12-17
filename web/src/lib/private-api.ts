import "server-only";
import {createClient} from "@/lib/supabase/server";
const BASE=(process.env.HYG_API_BASE_URL||"https://hygienic-marketplace.onrender.com").replace(/\/$/,"");
export async function privateApi<T>(path:string):Promise<T|null>{
 const supabase=await createClient();
 const {data:claims}=await supabase.auth.getClaims();
 if(!claims?.claims)return null;
 const {data:session}=await supabase.auth.getSession();
 const token=session.session?.access_token;
 if(!token)return null;
 try{
  const response=await fetch(BASE+path,{headers:{authorization:"Bearer "+token,accept:"application/json"},cache:"no-store"});
  if(!response.ok)return null;
  const body=await response.json() as {data:T};
  return body.data??null;
 }catch{return null;}
}