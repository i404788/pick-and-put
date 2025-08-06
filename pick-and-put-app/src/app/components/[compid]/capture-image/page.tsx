"use client";

import { Button, Card, Image, Select } from "antd";
import { useParams, useRouter } from "next/navigation";
import { useContext, useState } from "react";
import { ImageRef } from "@/bindings";
import { CaptureArgsController, useCaptureArgs } from "@/components/capture-args";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap, useApi, useFn, useWebP } from "@/lib/api";

export default function ComponentCaptureImage() {
  const compid = useParams().compid as string;
  const api = useContext(ApiContext);
  const router = useRouter();

  const { data: component, reload } = useApi(api.db_component_get, compid);

  const { src: oldImg } = useWebP(component?.image);

  const [feederId, $feederId] = useState<number>(1);

  const [cArgs, $cArgs] = useCaptureArgs();
  const {
    run: getFeederXY,
    running: gettingFeederXY,
    result: feederXY,
  } = useFn((id: number) => api.find_feeder_xy.mutate(id).then(unwrap));

  const {
    run: capture,
    running: capturing,
    result: imageRef,
  } = useFn(async () => {
    if (!feederXY) throw new Error("Feeder XY not set");
    const [x, y] = feederXY;

    const camLeft = feederId < 15 || (feederId > 33 && feederId < 51);

    await api.head_move_to_wait.mutate({
      align: camLeft ? "CamLeft" : "CamRight",
      x,
      y,
    });

    return api.camera_capture.query({ ...cArgs, side: camLeft ? "Left" : "Right" }).then(unwrap);
  });

  const { src: newImg } = useWebP(imageRef);

  const { running: submitting, run: submit } = useFn(async () => {
    if (!imageRef) throw new Error("No image captured");
    const comp = await api.db_component_get.query(compid).then(unwrap);
    await api.db_component_put.mutate({ ...comp, image: imageRef }).then(unwrap);

    router.push(`/components/${compid}`);
  });

  return (
    <div className="flex justify-center gap-4">
      {oldImg && (
        <Card title="Old image">
          <Image src={oldImg} alt="Old Image" width={200} height={200} />
        </Card>
      )}

      <Card title={`New image for ${component?.name}`}>
        <div className="grid gap-4 grid-cols-2">
          <div className="grid gap-2 content-start">
            <Select
              options={Array.from({ length: 66 }).map((_, i) => ({
                label: ` ${i + 1}`,
                value: i + 1,
              }))}
              prefix="Currently on feeder: "
              loading={gettingFeederXY}
              onChange={(value) => getFeederXY(+value)}
            />

            {feederXY && (
              <div>
                Feeder XY: {feederXY[0].toFixed(2)}, {feederXY[1].toFixed(2)}
              </div>
            )}

            <CaptureArgsController args={cArgs} onChange={$cArgs} />

            <div className="flex gap-2">
              <Button
                type={imageRef ? "default" : "primary"}
                disabled={!feederXY}
                loading={capturing || submitting}
                onClick={capture}
              >
                Capture image
              </Button>
              <Button
                type={imageRef ? "primary" : "default"}
                disabled={!imageRef}
                loading={submitting}
                onClick={submit}
              >
                Save image
              </Button>
            </div>
          </div>

          <div className="w-[364px] aspect-square">
            {!capturing && newImg && <Image src={newImg} alt="New Image" />}
          </div>
        </div>
      </Card>
    </div>
  );
}
