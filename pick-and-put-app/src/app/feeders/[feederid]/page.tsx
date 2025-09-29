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
import { Button, Card, Descriptions, Divider, Empty, Form, Image, Input, InputNumber, Select } from "antd";
import { useParams } from "next/navigation";
import { useContext, useEffect, useMemo, useState } from "react";
import type { AnyEventObject, StateFrom } from "xstate";
import { CameraSidebar } from "@/components/camera-sidebar";
import { ApiContext } from "@/components/layouts/context-provider";
import { useWebP } from "@/lib/api";
import { decimal } from "@/lib/decimal";

import { unwrap, useApiContext, useFn } from "@/lib/api";
import { useApi } from "@/lib/use-api";
import { useCaptureArgs } from "@/components/capture-args";
import useMessage from "antd/es/message/useMessage";
import { Feeder } from "@/bindings";
import { ulid } from "ulid";


export default function CreateFeederPage() {
  const api = useApiContext();
  const feederid = useParams().feederid as string;

  const [cArgs, $cArgs] = useCaptureArgs();

  const {data: feeder,} = useApi(async () => {
    if (feederid === 'new') {
      return {id: ulid(), origin: {position: {x: 300, y: 300, z: 0}, c: 0}, name: "New Feeder", behaviour: "NoAction", namespace: "Custom"};
    } else {
      return await api.db.feeders.get.query(feederid).then(unwrap);
    }
  });

  const [value, $value] = useState<Feeder>(feeder);

  const [xy, $xy] = useState<[number, number] | null>(feeder ? [feeder.origin.position.x, feeder.origin.position.y] : null);
  const [image, $image] = useState<string | null>(null);

  useEffect(() => {
    (async () => {
      if (feeder) {
        if (!xy) {
          $value(feeder)
          $xy([feeder.origin.position.x, feeder.origin.position.y]);
        } else {
          $image(await api.camera.capture_xy.query({x: xy![0], y: xy![1], align: "Center"}, {}).then(unwrap));
        }
      }
    })();
  }, [feeder, xy]);

  const { run: submit, running: submitting } = useFn(async () => {
    if (!value || !feeder) return;

    await api.db.feeders.set.mutate(feeder.id, { ...feeder, id: feeder.id }).then(unwrap);
  });
  

  const onXY = async (x: number, y: number, e: MouseEvent) => {
      $xy([xy[0] - x, xy[1] - y]);
  };

  const { src: calibSrc } = useWebP(image);
  if (!feeder) return <div>Loading...</div>;
   

  return (
      <div className="grid gap-4 grid-cols-[auto_1fr]">
        <CameraSidebar
          src={calibSrc}
          error={false}
          // onRetry={() => reload()}
          // retryDisabled={!$.can({ type: "retry" })}
          className="w-[300px]"
          args={{value: cArgs, onChange: (cArgs) => $cArgs(cArgs)}}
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
                value={(xy?? [0,0])[0]}
                onChange={(offsetX) => $xy([offsetX ?? xy[0], xy[1]])}
              />
            </Form.Item>
            <Form.Item label="Y">
              <InputNumber
                value={(xy ?? [0,0]) [1]}
                onChange={(offsetY) => $xy([xy[0], offsetY ?? xy[1]])}
              />
            </Form.Item>
          </Form>
          <Divider />
          <div className="flex justify-end">
            <Button onClick={submit} loading={submitting} type="primary">
              Submit
            </Button>
          </div>

        </Card>

      </div>
  )
}
