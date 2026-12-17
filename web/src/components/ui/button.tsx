import type {ComponentProps,ReactNode} from "react";
import Link from "next/link";
import {Button as BaseButton} from "@base-ui/react/button";
import {LoaderCircle} from "lucide-react";

export type ButtonVariant="primary"|"outline"|"quiet"|"light"|"danger";
export type ButtonSize="sm"|"md"|"lg"|"icon";
type PrimitiveProps=ComponentProps<typeof BaseButton>;

type ButtonProps=Omit<PrimitiveProps,"children"|"className"|"type"> & {
  children:ReactNode;
  variant?:ButtonVariant;
  size?:ButtonSize;
  type?:"button"|"submit"|"reset";
  className?:string;
  loading?:boolean;
  loadingLabel?:ReactNode;
  startIcon?:ReactNode;
  endIcon?:ReactNode;
};

const variants:Record<ButtonVariant,string>={
  primary:"button-primary",
  outline:"button-outline",
  quiet:"button-quiet",
  light:"button-light",
  danger:"button-danger",
};
const sizes:Record<ButtonSize,string>={
  sm:"button-sm",
  md:"button-md",
  lg:"button-lg",
  icon:"button-icon",
};
function classes(variant:ButtonVariant,size:ButtonSize,className?:string){
  return ["button",variants[variant],sizes[size],className].filter(Boolean).join(" ");
}

export function Button({
  children,variant="primary",size="md",type="submit",className,loading=false,
  loadingLabel,startIcon,endIcon,disabled,...props
}:ButtonProps){
  const pending=loading;
  return <BaseButton
    {...props}
    type={type}
    disabled={disabled||pending}
    aria-busy={pending||undefined}
    data-slot="button"
    data-variant={variant}
    data-size={size}
    data-loading={pending||undefined}
    className={classes(variant,size,className)}
  >
    {pending?<LoaderCircle className="button-spinner" aria-hidden="true"/>:startIcon}
    <span className="button-label">{pending?(loadingLabel!==undefined?loadingLabel:children):children}</span>
    {!pending&&endIcon}
  </BaseButton>;
}

type LinkProps=ComponentProps<typeof Link>;
type ButtonLinkProps=Omit<LinkProps,"className"> & {
  className?:string;
  variant?:ButtonVariant;
  size?:ButtonSize;
  startIcon?:ReactNode;
  endIcon?:ReactNode;
};

export function ButtonLink({
  children,variant="primary",size="md",className,startIcon,endIcon,...props
}:ButtonLinkProps){
  return <Link {...props} data-slot="button-link" data-variant={variant} data-size={size} className={classes(variant,size,className)}>
    {startIcon}<span className="button-label">{children}</span>{endIcon}
  </Link>;
}

export function IconButton({
  label,icon,variant="quiet",size="icon",...props
}:Omit<ButtonProps,"children"|"startIcon"|"endIcon"|"size"> & {label:string;icon:ReactNode;size?:ButtonSize}){
  return <Button {...props} type={props.type??"button"} variant={variant} size={size} aria-label={label} title={label}>
    {icon}
  </Button>;
}
