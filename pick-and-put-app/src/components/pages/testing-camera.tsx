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

  const [images, $images] = useState<string[]>();
  const [loading, $loading] = useState(false);
  const [contineus, $contineus] = useState(false);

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
      const url = await getWebP(api, resp).then(URL.createObjectURL);
      $images([url]);
    } finally {
      $loading(false);
    }
  }

  useEffect(() => {
    const int = setInterval(() => {
      if (contineus) {
        capture();
      }
    }, 1000);

    return () => clearInterval(int);
  }, [contineus]);

  async function captureAll() {
    try {
      $loading(true);
      const refs = await api.camera.captureAllNozzles.query(side, args).then(unwrap);
      const images = await Promise.all(
        Object.values(refs)
          .filter((img) => !!img)
          .map((img) => getWebP(api, img).then(URL.createObjectURL)),
      );

      $images(images);
    } finally {
      $loading(false);
    }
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
          <Button type="primary" className="flex-1" onClick={capture} loading={loading}>
            Capture image
          </Button>

          <Checkbox checked={contineus} onChange={(e) => $contineus(e.target.checked)}>
            Continuous
          </Checkbox>
        </div>

        <Button
          type="primary"
          className="w-full"
          onClick={captureAll}
          loading={loading}
          disabled={side !== "Back" && side !== "Front"}
        >
          Capture all nozzles
        </Button>

        <div className="flex justify-center gap-1">
          {images?.map((url, index) => (
            <CrossedImage src={url} key={index} />
          ))}
          {/* <CrossedImage src={url} /> */}

          {/* <InternalPreviewGroup>
						{images?.map((url, index) => (
							<Image
								key={url}
								src={url}
								alt={`Captured nozzle ${index + 1}`}
								className="aspect-square bg-red-100 flex-1 object-contain"
							/>
						))}
					</InternalPreviewGroup> */}
        </div>
      </div>
    </Card>
  );
}
