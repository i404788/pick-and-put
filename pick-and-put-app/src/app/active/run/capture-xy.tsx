import type { HookAPI } from "antd/es/modal/useModal";
import { type Api, getRawWebP, getWebP, unwrap } from "@/lib/api";
import { quickCrosshair } from "@/lib/quick-crosshair";

export async function captureXY({
  api,
  modal,
  nozzleId,
  x,
  y,
}: {
  api: Api;
  modal: HookAPI;
  nozzleId?: number;
  x: number;
  y: number;
}) {
  const image = await api.activeRun.pcbXYCapture.mutate(x, y, nozzleId ?? null).then(unwrap);

  const webp = await getRawWebP(image, api);
  const src = await quickCrosshair(webp);

  modal.info({
    content: (
      // biome-ignore lint/performance/noImgElement: We must for the sake of showing the image
      <img
        src={src}
        alt={`Crosshair at ${x}, ${y}`}
      />
    ),
    title: "Crosshair",
    width: 600,
  });
}
