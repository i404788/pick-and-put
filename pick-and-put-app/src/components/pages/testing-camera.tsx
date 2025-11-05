"use client";
import { Button, Card, Checkbox, Radio, Slider } from "antd";
import { useEffect, useState } from "react";
import type { CameraSide, CaptureArgs } from "@/bindings";
import { type Api, getWebP, unwrap } from "@/lib/api";
import { CrossedImage } from "../camera-sidebar";

export function TestingCamera({ api }: { api: Api }) {
  const sides = [
    { label: "Back", value: "Back" satisfies CameraSide },
    { label: "Front", value: "Front" satisfies CameraSide },
    { label: "Left", value: "Left" satisfies CameraSide },
    { label: "Right", value: "Right" satisfies CameraSide },
  ];

  const [images, $images] = useState<URL[]>();
  const [loading, $loading] = useState(false);
  const [stream, $stream] = useState(false);

  const [side, $side] = useState<CameraSide>("Left");
  const [args, $args] = useState<CaptureArgs>({
    brightness_prec: 0.1,
    flash_inner: true,
    flash_middle: true,
    flash_outer: true,
  });

  useEffect(() => {
    if (typeof window === "undefined") {
      return;
    }
    const fn = (e) => {
      if (e.key === "C") {
        e.preventDefault();
        e.stopPropagation();
        capture();
      }
    };

    window.addEventListener("keydown", fn);
    return () => {
      window.removeEventListener("keydown", fn);
    };
  }, [args, api]);

  async function capture() {
    try {
      $loading(true);
      const resp = await api.camera.capture.query(side, args).then(unwrap);
      const url = await getWebP(resp);
      $images([url]);
    } finally {
      $loading(false);
    }
  }

  // useEffect(() => {
  //   const int = setInterval(() => {
  //     if (contineus) {
  //       capture();
  //     }
  //   }, 1000);

  //   return () => clearInterval(int);
  // }, [contineus]);

  async function captureAll() {
    try {
      $loading(true);
      const refs = await api.camera.captureAllNozzles.query(side, args).then(unwrap);
      const images = await Promise.all(
        Object.values(refs)
          .filter((img) => !!img)
          .map((img) => getWebP(img)),
      );

      $images(images);
    } finally {
      $loading(false);
    }
  }

  function getStreamUrl() {
    const streamUrl = new URL(`http://192.168.3.168:9944/mjpeg/${side}`);
    streamUrl.searchParams.append("brightness_prec", String(args.brightness_prec ?? 0.6));
    streamUrl.searchParams.append("flash_inner", String(args.flash_inner ?? true));
    streamUrl.searchParams.append("flash_middle", String(args.flash_middle ?? true));
    streamUrl.searchParams.append("flash_outer", String(args.flash_outer ?? true));
    return streamUrl.toString();
  }

  return (
    <Card title="Cameras">
      <div className="grid gap-2">
        <Radio.Group
          block
          value={side}
          optionType="button"
          buttonStyle="solid"
          onChange={(event) => $side(event.target.value as CameraSide)}
          options={sides}
          disabled={loading}
        />

        <Slider
          value={args.brightness_prec! * 100}
          onChange={(value) => $args({ ...args, brightness_prec: value / 100 })}
        />

        <Checkbox
          checked={args.flash_outer}
          onChange={(val) => $args({ ...args, flash_outer: val.target.checked })}
        >
          Flash outer
        </Checkbox>
        <Checkbox
          checked={args.flash_middle}
          onChange={(val) => $args({ ...args, flash_middle: val.target.checked })}
        >
          Flash middle
        </Checkbox>
        <Checkbox
          checked={args.flash_inner}
          onChange={(val) => $args({ ...args, flash_inner: val.target.checked })}
        >
          Flash inner
        </Checkbox>

        <div className="flex gap-2 items-center">
          <Button
            disabled={stream}
            type="primary"
            className="flex-1"
            onClick={capture}
            loading={loading}
          >
            Capture image
          </Button>

          <Button
            disabled={stream || side === "Left" || side === "Right"}
            type="primary"
            className="flex-1"
            onClick={captureAll}
            loading={loading}
          >
            Capture all nozzles
          </Button>

          <Checkbox
            checked={stream}
            onChange={(e) => $stream(e.target.checked)}
          >
            Stream
          </Checkbox>
        </div>

        <div className="flex justify-center gap-1 flex-wrap">
          {stream && <CrossedImage src={getStreamUrl()} />}
          {images?.map((url, index) => (
            <div
              key={index}
              style={{ width: "48%" }}
            >
              <CrossedImage
                src={url}
                key={index}
              />
            </div>
          ))}
        </div>
      </div>
    </Card>
  );
}
