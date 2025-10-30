"use client";

import {
  ArrowLeftOutlined,
  ColumnHeightOutlined,
  DeleteFilled,
  NumberOutlined,
  ReloadOutlined,
  ToolOutlined,
} from "@ant-design/icons";
import { useMachine } from "@xstate/react";
import {
  Button,
  Card,
  Descriptions,
  Divider,
  Empty,
  Form,
  Image,
  Input,
  InputNumber,
  Select,
} from "antd";
import useMessage from "antd/es/message/useMessage";
import { useParams } from "next/navigation";
import { useContext, useEffect, useMemo, useState } from "react";
import { ulid } from "ulid";
import type { AnyEventObject, StateFrom } from "xstate";
import { Feeder } from "@/bindings";
import { CameraSidebar } from "@/components/camera-sidebar";
import { useCaptureArgs } from "@/components/capture-args";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap, useApiContext, useFn, useWebP } from "@/lib/api";
import { assert } from "@/lib/assert";
import { debounce, useDebounce } from "@/lib/debounce";
import { decimal } from "@/lib/decimal";
import { useApi } from "@/lib/use-api";

export default function CreateFeederPage() {
  const api = useApiContext();
  const feederid = useParams().feederid as string;
  const default_feeder: Feeder = {
    id: ulid(),
    origin: { position: { x: 300, y: 300, z: 0 }, c: 0 },
    name: "New Feeder",
    behaviour: "NoAction",
    namespace: "Custom",
  };

  const [cArgs, $cArgs] = useCaptureArgs();
  const [value, $value] = useState<Feeder>(default_feeder);

  const { data: feeder } = useApi(async () => {
    if (feederid === "new") {
      return default_feeder;
    } else {
      let feeder = await api.db.feeders.get.query(feederid).then(unwrap);
      $value(feeder);
      return feeder;
    }
  });

  const [image, $image] = useState<string | null>(null);

  const updateCamera = useDebounce(async () => {
    if (feeder) {
      $image(
        await api.camera.captureXY
          .query({ x: value.origin.position.x, y: value.origin.position.y, align: "Center" }, {})
          .then(unwrap),
      );
    }
  }, 500);

  useEffect(() => {
    updateCamera();
  }, [feeder, value]);

  const { run: submit, running: submitting } = useFn(async () => {
    if (!value || !feeder) return;

    await api.db.feeders.set.mutate(feeder.id, { ...value, id: feeder.id }).then(unwrap);
  });

  const onXY = async (x: number, y: number, e: MouseEvent) => {
    let newX = value.origin.position.x - x;
    let newY = value.origin.position.y - y;
    $value({
      ...value,
      origin: { ...value.origin, position: { ...value.origin.position, x: newX, y: newY } },
    });
  };

  const { src: calibSrc } = useWebP(image);
  const trayId =
    !!feeder && feeder.behaviour !== "NoAction" && "Tray" in feeder.behaviour
      ? feeder?.behaviour.Tray.id
      : null;

  if (!feeder) return <div>Loading...</div>;

  return (
    <div className="grid gap-4 grid-cols-[auto_1fr]">
      <CameraSidebar
        src={calibSrc}
        error={false}
        // onRetry={() => reload()}
        // retryDisabled={!$.can({ type: "retry" })}
        className="w-[300px]"
        args={{ value: cArgs, onChange: (cArgs) => $cArgs(cArgs) }}
        onXY={onXY}
      />
      <Card title="Parameters">
        <Form>
          <Form.Item label="Name">
            <Input
              value={value?.name}
              onChange={(ev) => $value({ ...value, name: ev.target.value })}
            />
          </Form.Item>

          <Form.Item label="X">
            <InputNumber
              value={value.origin.position.x}
              onChange={(newX) =>
                $value({
                  ...value,
                  origin: {
                    ...value.origin,
                    position: { ...value.origin.position, x: newX ?? value.origin.position.x },
                  },
                })
              }
            />
          </Form.Item>
          <Form.Item label="Y">
            <InputNumber
              value={value.origin.position.y}
              onChange={(newY) =>
                $value({
                  ...value,
                  origin: {
                    ...value.origin,
                    position: { ...value.origin.position, y: newY ?? value.origin.position.y },
                  },
                })
              }
            />
          </Form.Item>

          <Form.Item label="Z">
            <InputNumber
              value={value.origin.position.z}
              onChange={(newZ) =>
                $value({
                  ...value,
                  origin: {
                    ...value.origin,
                    position: { ...value.origin.position, z: newZ ?? value.origin.position.z },
                  },
                })
              }
            />
          </Form.Item>

          <Form.Item label="C">
            <InputNumber
              value={value.origin.c ?? 0}
              onChange={(newC) =>
                $value({ ...value, origin: { ...value.origin, c: newC ?? value.origin.c } })
              }
            />
          </Form.Item>
        </Form>
        <Divider />
        <div className="flex justify-end gap-2">
          <Button
            onClick={submit}
            loading={submitting}
            type="primary"
          >
            Submit
          </Button>
        </div>
      </Card>

      <div></div>

      {trayId && (
        <TrayCard
          feeder={feeder}
          trayId={trayId}
        />
      )}
    </div>
  );
}

function TrayCard({ feeder, trayId }: { feeder: Feeder; trayId: string }) {
  const api = useApiContext();
  const { data: tray } = useApi(api.db.trays.get, trayId);

  const { run: scan, running: scanning } = useFn(async () => {
    const result = await api.db.feeders.scanFeederTray.mutate(feeder.id).then(unwrap);
    console.log(result);
  });

  if (!tray) return null;

  return (
    <Card title={`Tray: ${tray.name}`}>
      <div className="flex justify-end gap-2">
        <Button
          onClick={scan}
          loading={scanning}
          variant="filled"
          color="green"
        >
          Scan tray
        </Button>
      </div>
    </Card>
  );
}
