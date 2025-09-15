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
import { Button, Card, Descriptions, Empty, Form, Image, Input, InputNumber, Select } from "antd";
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


export default function CreateTrayPage() {
  const api = useApiContext();
  const feederid = useParams().feederid as string;

  const [cArgs, $cArgs] = useCaptureArgs();
  
  const {data: feeder,} = useApi(async () => {
    return await api.db.feeders.get.query(feederid).then(unwrap);
  });

  const [xy, $xy] = useState<[number, number] | null>(null);
  const [image, $image] = useState<string | null>(null);

  useEffect(() => {
    (async () => {
      if (feeder) {
        if (!xy) {
          $xy([feeder.origin.position.x, feeder.origin.position.y]);
        } else {
          $image(await api.camera.capture_xy.query({x: xy![0], y: xy![1], align: "Center"}, {}).then(unwrap));
        }
      }
    })();
  }, [feeder, xy]);
  

  const onXY = async (x: number, y: number, e: MouseEvent) => {
      $xy([xy[0] - x, xy[1] - y]);
  };
  
  const { src: calibSrc } = useWebP(image);

  return (
      <div>
        <CameraSidebar
          src={calibSrc}
          error={false}
          // onRetry={() => reload()}
          // retryDisabled={!$.can({ type: "retry" })}
          className="w-[300px]"
          args={{value: cArgs, onChange: (cArgs) => $cArgs(cArgs)}}
          onXY={onXY}
        />
        <Card title="Offset XY">
          <Form>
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
        </Card>

      </div>
  )
}
