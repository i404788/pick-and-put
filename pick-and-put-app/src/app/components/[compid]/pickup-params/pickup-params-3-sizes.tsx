import { Button, Card, Form, InputNumber, Image } from "antd";
import { useEffect, useState } from "react";
import type { ImageEntry, TransformXYZC } from "@/bindings";
import { ImageEntryComp } from "@/components/image-ref-image";
import { getRawWebP, unwrap, useFn } from "@/lib/api";
import { assert } from "@/lib/assert";
import { fromPxToMm } from "@/lib/from-px-to-mm";
import { useApi } from "@/lib/use-api";
import { AngledRect, findBoundingRect, ImageWasm } from "@/pnp-lib/pick_and_put_lib";
import type { PickupParamsProps } from "./page";
import { sumXYZC } from "./pickup-params-1-offset-xy";

type OffsetDoneForm = {
  sizeX: number;
  sizeY: number;
  sizeZ: number;
};

export function PickupParamsSizes({ api, state, $state }: PickupParamsProps) {
  const [form] = Form.useForm<OffsetDoneForm>();
  const { data } = useApi(() => api.db.compDefs.get.query(state.compDefId));

  const {
    run: capture,
    running: capturing,
    result: captured,
  } = useFn(async () => {
    const { nozzleId, feederId, params } = state;
    assert(nozzleId, "`nozzleId` is required");
    assert(feederId, "`feederId` is required");
    assert(params, "`compDefId` is required");

    await api.nozzle.action.mutate(nozzleId, "SuckStart").then(unwrap);
    const imageRef = await api.camera.captureNozzle
      .query(nozzleId, "Front", { ...(data.captureArgs ?? {}) , z_offset: Number(form.getFieldValue("sizeZ") ?? 0) })
      .then(unwrap);

    if (state.dataFeeder?.behaviour.kind === "Tray") {
      assert(state.feeder, "`feeder` is required");
      assert(state.params, "`params` is required");
      const { position } = sumXYZC(state.feeder, state.params);

      await api.placedown
        .mutate(nozzleId, {
          to: "Place",
          x: position.x,
          y: position.y,
          z: position.z,
          rotation: 0,
        })
        .then(unwrap);
    } else {
      await api.placedown.mutate(nozzleId, { to: "Waste" }).then(unwrap);
    }

    await api.db.feeders.actuate.mutate(feederId, "Close");

    const webp = await getRawWebP(imageRef, api);
    const bytes = new Uint8Array(await webp.arrayBuffer());
    const wasmImage = ImageWasm.fromWebp(bytes);

    const rect = findBoundingRect(wasmImage);
    if (rect) {
      wasmImage.drawAngledRect(rect);
      form.setFieldValue("sizeX", fromPxToMm(rect.width, "Front"));
      form.setFieldValue("sizeY", fromPxToMm(rect.height, "Front"));
    }

    return {
      imageUrl: URL.createObjectURL(new Blob([wasmImage.toWebp()], { type: "image/webp" })),
      imageRef,
      rect,
    };
  });

  const { run: submit, running: submitting } = useFn(async (values: OffsetDoneForm) => {
    assert(data, "`data` is required");
    assert(state.compDefId, "`compDefId` is required");
    assert(state.params, "`compDefId` is required");
    assert(captured, "`compDefId` is required");

    await api.db.compDefs.set
      .mutate(state.compDefId, {
        ...data,
        feederParams: { confirmed: false, offset: state.params },
        sizeX: values.sizeX,
        sizeY: values.sizeY,
        sizeZ: values.sizeZ,
        image: captured.imageRef.id,
      })
      .then(unwrap);

    $state({ step: "done" });
  });

  if (!data) {
    return null;
  }

  return (
    <Card
      className="w-xl m-auto"
      title="Offset XY"
    >
      <Form
        form={form}
        name="basic"
        labelCol={{ span: 5 }}
        initialValues={{ sizeX: data.sizeX, sizeY: data.sizeY, sizeZ: data.sizeZ }}
        onFinish={submit}
        autoComplete="off"
      >
        <Form.Item<OffsetDoneForm>
          label="Size X"
          name="sizeX"
        >
          <InputNumber<number> />
        </Form.Item>

        <Form.Item<OffsetDoneForm>
          label="Size Y"
          name="sizeY"
        >
          <InputNumber<number> />
        </Form.Item>

        <Form.Item<OffsetDoneForm>
          label="Size Z"
          name="sizeZ"
        >
          <InputNumber<number> />
        </Form.Item>

        <Form.Item<OffsetDoneForm>
          label="Image"
          name="sizeZ"
        >
          {captured && (
            <Image
              className="w-64 rounded-md"
              src={captured?.imageUrl}
              alt="Captured"
            />
          )}
        </Form.Item>

        <Form.Item label={null}>
          <div className="flex gap-2">
            <Button
              type={captured ? "default" : "primary"}
              loading={capturing}
              onClick={capture}
            >
              Test & Capture
            </Button>
            <Button
              loading={submitting}
              type={!captured ? "default" : "primary"}
              disabled={!captured}
              htmlType="submit"
            >
              Save
            </Button>
          </div>
        </Form.Item>
      </Form>
    </Card>
  );
}
