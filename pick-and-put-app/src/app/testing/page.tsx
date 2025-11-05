"use client";
import { Button, Card, Checkbox } from "antd";
import useMessage from "antd/es/message/useMessage";
import { useContext, useEffect, useRef, useState } from "react";
import { ApiContext } from "@/components/layouts/context-provider";
import { TestingCamera } from "@/components/pages/testing-camera";
import { TestingCameraNozzle } from "@/components/pages/testing-camera-nozzle";
import { TestingConveyor } from "@/components/pages/testing-conveyor";
import { TestingHead } from "@/components/pages/testing-head";
import { TestingNozzles } from "@/components/pages/testing-nozzles";
import { unwrap } from "@/lib/api";
import { TestingBigCamera } from "@/components/pages/testing-bigcamera";

export default function TestingPage() {
  const api = useContext(ApiContext);

  // api.useEffect((msg) => {
  // 	if (msg.type === "Errored") {
  // 		const error = msg.intoErrored();
  // 		console.error("Received error:", error.message);
  // 	} else {
  // 		console.log(`Received ${msg.type}:`, msg.toJSON());
  // 	}
  // });

  // Counts up until > 4*10 cycles
  const [warmup, $warmup] = useState(0);
  const warmupRef = useRef(warmup);
  warmupRef.current = warmup;

  const warm_up_positions = [{x: 10, y: 10}, {x: 10, y: 500}, {x: 570, y: 500}, {x: 570, y: 10}];
  const tonext_warmup = async () => {
      console.log(warmupRef)
      if (warmupRef.current > 0) {
        const next_pos = warm_up_positions[warmupRef.current % 4];
        await api.head.moveToWait.mutate({...next_pos, align: 'Center'})
    
        if (warmupRef.current > 100 || warmupRef.current === 0) {
          $warmup(0)
        } else {
          $warmup(warmupRef.current + 1);
        }
      }
  };

  useEffect(() => {
      if (warmup > 0) {
        setTimeout(tonext_warmup, 2000);
      }
  }, [warmup]); // has no dependency - this will be called on-component-mount


  const [msg, context] = useMessage();
  async function reinitializeNozzle() {
    await api.nozzle.reset.mutate().then(unwrap);
    msg.success("Reinitialized nozzle");
  }

  async function reinitializeHead() {
    await api.head.initialize.mutate().then(unwrap);
    msg.success("Reinitialized head");
  }

  async function reinitializeOffsetNozzles() {
    await api.head.scanOffsetNozzles.mutate().then(unwrap);
    msg.success("Reinitialized offset nozzles");
  }

  async function ReinitializeHeadCamera() {
    await api.head.scanOffsetCameras.mutate().then(unwrap);
    msg.success("Reinitialized head camera");
  }

  return (
    <div className="grid gi xl:grid-cols-3 grid-cols-2 gap-4">
      {context}

      <TestingHead api={api} />
      <TestingNozzles api={api} />
      <TestingCamera api={api} />
      <TestingConveyor api={api} />
      <TestingCameraNozzle api={api} />

      <div className="flex gap-2 flex-wrap content-start">
        <Button className="flex-1" onClick={reinitializeHead}>
          Reinitialize head
        </Button>
        <Button className="flex-1" onClick={reinitializeNozzle}>
          Reinitialize nozzle
        </Button>
        <Button className="flex-1" onClick={reinitializeOffsetNozzles}>
          Reinitialize offset nozzle
        </Button>
        <Button className="flex-1" onClick={ReinitializeHeadCamera}>
          Reinitialize head camera
        </Button>
        <Checkbox checked={warmup > 0} onChange={(e) => $warmup(e.target.checked ? 1 : 0)}>
          Warm Up
        </Checkbox>

      </div>

      <TestingBigCamera api={api} />
    </div>
  );
}
