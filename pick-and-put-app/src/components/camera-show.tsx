import { useState } from "react";
import { getWebP, unwrap, useApiContext } from "../lib/api";
import { quickCrosshair } from "../lib/quick-crosshair";

export async function CameraShowController(props: {
  image_id: string,
  position: [number, number],
  crosshair?: boolean,
  active_pcb?: any })
{
    const api = useApiContext();

    const webp = await getWebP(api, props.image_id);
    let url = URL.createObjectURL(webp);
    if (props.crosshair) {
      url = await quickCrosshair(url);   
    }

    const top_layer = await api.activeProgram.layer_svg("F.Cu").then(unwrap);
    const svg_blob = new Blob([top_layer], {type: "image/svg+xml"});
    let svg_url = URL.createObjectURL(svg_blob);


}
