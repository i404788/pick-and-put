import type Konva from "konva";
import { Group } from "konva/lib/Group";
import { useRef, useState } from "react";
import { ImageEntry } from "@/bindings";
import { getWebP, unwrap, useApiContext, useFn } from "@/lib/api";
import { fromPxToMm } from "@/lib/from-px-to-mm";
import { useCaptureArgs } from "../capture-args";

export const MINIMAP_CONSTS = {
  WIDTH: 815,
  HEIGHT: 525,
  OFFSET_X: -100,

  TRAY_WASTE_Y: 448,
};

function toPx(xy: "x" | "y", value: number): number {
  return xy === "x" ? value - MINIMAP_CONSTS.OFFSET_X : MINIMAP_CONSTS.HEIGHT - value;
}

function toMm(xy: "x" | "y", value: number): number {
  return xy === "x" ? MINIMAP_CONSTS.OFFSET_X + value : MINIMAP_CONSTS.HEIGHT - value;
}

export interface MinimapTarget {
  xMm: number;
  yMm: number;
  width: number;
  height: number;
}

export interface MinimapImage {
  key: string;
  x: number;
  y: number;
  width: number;
  height: number;
  image: HTMLImageElement;
}

export interface MinimapApi {
  loading: boolean;
  images: MinimapImage[];
  clearImages(): void;

  captureTarget(target: MinimapTarget): Promise<ImageEntry>;
  captureXY(xMm: number, yMm: number): Promise<ImageEntry>;

  toPx(xy: "x" | "y", value: number): number;
  toMm(xy: "x" | "y", value: number): number;
}

export function UseMinimapApi(): MinimapApi {
  const api = useApiContext();
  const stageRef = useRef<Konva.Stage>(null);

  const transformerRef = useRef(null);
  const targetRef = useRef(null);

  const [images, $images] = useState<MinimapImage[]>([]);
  const [cArgs, setCArgs] = useCaptureArgs();

  const [box, $box] = useState<MinimapTarget>();
  const [cursor, $cursor] = useState({ xMm: 0, yMm: 0 });
  const wMm = fromPxToMm(480, "Left");

  const { run: captureXY, running: capturingXY } = useFn(async (xMm: number, yMm: number) => {
    const entry = await api.camera.captureXY
      .query({ x: xMm, y: yMm, align: "Center" }, cArgs)
      .then(unwrap);

    const url = await getWebP(entry);
    const image = document.createElement("img");
    image.src = url.toString();

    $images((prev) => [
      ...prev,
      {
        key: Date.now().toString(),
        x: toPx("x", xMm) - wMm / 2,
        y: toPx("y", yMm) - wMm / 2,
        width: wMm,
        height: wMm,
        image,
      },
    ]);

    return entry;
  });

  const { run: captureTarget, running: capturingTarget } = useFn(async (target: MinimapTarget) => {
    const entry = await api.camera.captureBig
      .query(target.xMm, target.yMm, target.width, target.height, cArgs)
      .then(unwrap);

    const url = await getWebP(entry);
    const image = document.createElement("img");
    image.src = url.toString();

    $images((prev) => [
      ...prev,
      {
        key: Date.now().toString(),
        x: toPx("x", target.xMm),
        y: toPx("y", target.yMm),
        width: target.width,
        height: target.height,
        image,
      },
    ]);

    return entry;
  });

  return {
    loading: capturingXY || capturingTarget,
    clearImages: () => $images([]),
    captureTarget,
    captureXY,
    images,
    toMm,
    toPx,
  };
}
