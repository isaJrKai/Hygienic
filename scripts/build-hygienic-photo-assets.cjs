#!/usr/bin/env node
"use strict";
const fs = require("node:fs");
const path = require("node:path");
const sharp = require("sharp");
const root = path.resolve(__dirname, "..");
const publicDir = path.join(root, "web", "public", "images");
const categoryDir = path.join(publicDir, "categories");
const photos = [
  {key:"hero",file:"/images/laundry-hero.webp",purpose:"Homepage hero: everyday laundry and the real washing-machine visual",photographer:"RDNE Stock project",photoId:5591639,sourceUrl:"https://www.pexels.com/photo/a-woman-wearing-a-white-shirt-doing-a-laundry-5591639/",sourceDimensions:"6482x4321",width:1600,height:1280,quality:82},
  {key:"home-sanitation",file:"/images/categories/home-sanitation.webp",purpose:"Home sanitation category",photographer:"Lisa Anna",photoId:19846385,sourceUrl:"https://www.pexels.com/photo/white-washing-machine-with-beige-towels-19846385/",sourceDimensions:"5999x4000",width:1000,height:720,quality:80},
  {key:"oral-dental",file:"/images/categories/oral-dental.webp",purpose:"Oral and dental health category",photographer:"Tima Miroshnichenko",photoId:6763078,sourceUrl:"https://www.pexels.com/photo/a-man-brushing-his-teeth-6763078/",sourceDimensions:"3657x5485",width:1000,height:720,quality:80},
  {key:"womens-menstrual",file:"/images/categories/womens-menstrual.webp",purpose:"Women’s health and menstrual-care category",photographer:"Cliff Booth",photoId:6590809,sourceUrl:"https://www.pexels.com/photo/menstrual-pads-on-blue-background-6590809/",sourceDimensions:"7360x4912",width:1000,height:720,quality:80},
  {key:"mens-grooming",file:"/images/categories/mens-grooming.webp",purpose:"Men’s grooming category",photographer:"RDNE Stock project",photoId:7697316,sourceUrl:"https://www.pexels.com/photo/person-holding-a-gold-razor-7697316/",sourceDimensions:"6720x4480",width:1000,height:720,quality:80},
  {key:"skin-body",file:"/images/categories/skin-body.webp",purpose:"Skin and body care category",photographer:"RDNE Stock project",photoId:6724435,sourceUrl:"https://www.pexels.com/photo/a-man-using-face-cream-6724435/",sourceDimensions:"4379x6569",width:1000,height:720,quality:80},
  {key:"sexual-health",file:"/images/categories/sexual-health.webp",purpose:"Sexual-health category, where available",photographer:"Cedric Fauntleroy",photoId:4266944,sourceUrl:"https://www.pexels.com/photo/a-woman-talking-to-a-doctor-4266944/",sourceDimensions:"5497x8245",width:1000,height:720,quality:80},
  {key:"hair-scalp",file:"/images/categories/hair-scalp.webp",purpose:"Hair and scalp care category",photographer:"cottonbro studio",photoId:3993444,sourceUrl:"https://www.pexels.com/photo/woman-getting-her-hair-shampoo-3993444/",sourceDimensions:"4000x6000",width:1000,height:720,quality:80},
  {key:"hand-nail",file:"/images/categories/hand-nail.webp",purpose:"Hand and nail care category",photographer:"Gabriel Puyén",photoId:6135685,sourceUrl:"https://www.pexels.com/photo/photo-of-a-person-getting-a-manicure-6135685/",sourceDimensions:"4000x6000",width:1000,height:720,quality:80},
  {key:"eye-optic",file:"/images/categories/eye-optic.webp",purpose:"Eye and optical-care category",photographer:"Antoni Shkraba",photoId:6749697,sourceUrl:"https://www.pexels.com/photo/a-man-having-an-eye-examination-6749697/",sourceDimensions:"5485x3657",width:1000,height:720,quality:80},
  {key:"ear-hearing",file:"/images/categories/ear-hearing.webp",purpose:"Ear and hearing-care category",photographer:"kaboompics",photoId:5206951,sourceUrl:"https://www.pexels.com/photo/a-patient-having-ear-examination-5206951/",sourceDimensions:"6720x4480",width:1000,height:720,quality:80},
  {key:"nose-respiratory",file:"/images/categories/nose-respiratory.webp",purpose:"Nose and respiratory-hygiene category",photographer:"Katie Harp",photoId:4998554,sourceUrl:"https://www.pexels.com/photo/white-plastic-bottle-and-face-mask-4998554/",sourceDimensions:"4000x2667",width:1000,height:720,quality:80},
  {key:"baby-child",file:"/images/categories/baby-child.webp",purpose:"Baby and child care category",photographer:"RDNE Stock project",photoId:6849414,sourceUrl:"https://www.pexels.com/photo/a-person-bathing-a-baby-in-baby-tub-6849414/",sourceDimensions:"5971x3981",width:1000,height:720,quality:80},
  {key:"specialist-doctor",file:"/images/specialist-doctor.webp",purpose:"Specialist page introduction: illustrative image of a Black woman medical professional",photographer:"cottonbro studio",photoId:7578811,sourceUrl:"https://www.pexels.com/photo/smiling-doctor-by-table-7578811/",sourceDimensions:"4480x6720",width:1200,height:960,quality:82}
];
async function main() {
  fs.mkdirSync(categoryDir, {recursive:true});
  const manifestAssets = [];
  for (const photo of photos) {
    const source = "https://images.pexels.com/photos/" + photo.photoId + "/pexels-photo-" + photo.photoId + ".jpeg?auto=compress&cs=tinysrgb&w=2000&q=88";
    const response = await fetch(source, {headers:{"User-Agent":"Hygienic-Photo-Asset-Build/1.0"}});
    if (!response.ok) throw new Error("Pexels download failed for " + photo.photoId + ": HTTP " + response.status);
    const original = Buffer.from(await response.arrayBuffer());
    const output = photo.key === "hero" ? path.join(publicDir,"laundry-hero.webp") : photo.key === "specialist-doctor" ? path.join(publicDir,"specialist-doctor.webp") : path.join(categoryDir,photo.key+".webp");
    await sharp(original).rotate().toColourspace("srgb").resize({width:photo.width,height:photo.height,fit:"cover",position:"attention",withoutEnlargement:true}).webp({quality:photo.quality,effort:6,smartSubsample:true}).toFile(output);
    const metadata = await sharp(output).metadata();
    const size = fs.statSync(output).size;
    console.log(photo.file + ": " + metadata.width + "x" + metadata.height + ", " + size + " bytes");
    manifestAssets.push({file:photo.file,purpose:photo.purpose,photographer:photo.photographer,sourceUrl:photo.sourceUrl,pexelsPhotoId:photo.photoId,sourceDimensions:photo.sourceDimensions,output:"WebP, "+metadata.width+"x"+metadata.height,sizeBytes:size});
  }
  const manifest = {collection:"Hygienic application photography",generatedAt:new Date().toISOString().slice(0,10),sourcePlatform:"Pexels",license:{name:"Pexels License",url:"https://www.pexels.com/license/",sourcePageStatus:"Each source page displayed the photo as Free / Free to use when selected.",notes:"Attribution is recorded for provenance even where the Pexels License does not require it. Do not use a photograph in a way that implies the depicted person endorses Hygienic or a listed product."},assets:manifestAssets};
  fs.writeFileSync(path.join(publicDir,"ATTRIBUTIONS.json"),JSON.stringify(manifest,null,2)+"\n");
}
main().catch(error=>{console.error(error);process.exitCode=1;});
