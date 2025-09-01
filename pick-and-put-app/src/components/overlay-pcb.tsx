/** biome-ignore-all lint/performance/noImgElement: <explanation> */
import { useEffect, useState } from "react";
import type { ActiveProgram } from "@/bindings";
import { KicadPcbFile } from "@/pnp-lib/pick_and_put_lib";
import { unwrap, useApiContext, useWebP } from "../lib/api";

export function OverlayPcb(props: {
  entryId?: string | null;
  nozzleId: number;
  activeProgram: ActiveProgram;
}) {
  const { src: imageSrc } = useWebP(props.entryId ?? undefined);
  const [svgSrc, setSvgSrc] = useState<string>();
  const [svgMatrix, setSvgMatrix] = useState<string>();
  const api = useApiContext();

  useEffect(() => {
    fetch(`/files/${props.activeProgram.program.kicadFilePath}`)
      .then((resp) => resp.blob())
      .then((blob) => blob.bytes())
      .then((bytes) => new KicadPcbFile("name", bytes).getSvg("F.Cu"))
      .then((svg) => new Blob([svg.buffer], { type: "image/svg+xml" }))
      .then((blob) => URL.createObjectURL(blob))
      .then(setSvgSrc);
  }, [props.activeProgram.program.kicadFilePath]);

  useEffect(() => {
    api.activeProgram.getMatrix.query(props.nozzleId).then(unwrap).then(setSvgMatrix);
  }, [props.activeProgram, props.nozzleId]);

  return (
    <div className="relative">
      {imageSrc && <img className="absolute inset-0" src={imageSrc} alt="" />}
      {svgSrc && (
        <img
          src={svgSrc}
          className="absolute inset-0"
          style={{ transform: svgMatrix ? `matrix(${svgMatrix})` : undefined }}
          alt="PCB Overlay"
        />
      )}
    </div>
  );
}
