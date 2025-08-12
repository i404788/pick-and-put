"use client";
import { Button, Descriptions, Table } from "antd";
import Card from "antd/es/card/Card";
import { useParams } from "next/navigation";
import { useState } from "react";
import { unique } from "remeda";
import type { Align, ImageEntry, ProgramDef } from "@/bindings";
import { CameraSidebar } from "@/components/camera-sidebar";
import { unwrap, useApiContext, useWebP } from "@/lib/api";
import { useApi } from "@/lib/use-api";
import { ProgramTable } from "../upload/page";

export default function ProgramsPage() {
  const id = useParams().programDefId!.toString();
  const api = useApiContext();
  const [image, $image] = useState<ImageEntry>();
  const { data: programDef } = useApi(api.db.programDefs.get, id);
  const { data: components } = useApi(async (program?: ProgramDef) => {
    if (!program) return undefined;

    const components = await Promise.all(
      unique(program.components.map((c) => c.id)).map((id) =>
        api.db.components.get.query(id).then(unwrap),
      ),
    );

    return Object.fromEntries(components.map((comp) => [comp.id, comp]));
  }, programDef);

  async function movePoint(x: number, y: number) {
    const position = await api.positionOf
      .query({
        OnPcb: {
          x,
          y,
          pcb_width: programDef?.boardSize[0] ?? 0,
          pcb_height: programDef?.boardSize[1] ?? 0,
        },
      })
      .then(unwrap);

    await api.head.moveToWait
      .mutate({
        align: { Nozzle: 1 },
        x: position[0],
        y: position[1],
      })
      .then(unwrap);

    await api.nozzle.moveTo
      .mutate({
        id: 1,
        position: 150,
        speed: 50,
      })
      .then(unwrap);
  }
  async function moveCapture(x: number, y: number) {
    const position = await api.positionOf
      .query({
        OnPcb: {
          x,
          y,
          pcb_width: programDef?.boardSize[0] ?? 0,
          pcb_height: programDef?.boardSize[1] ?? 0,
        },
      })
      .then(unwrap);

    await api.head.moveToWait
      .mutate({
        align: "CamRight",
        x: position[0],
        y: position[1],
      })
      .then(unwrap);

    const image = await api.camera.capture
      .query("Right", {
        brightness_prec: 0.1,
        flash_middle: false,
        flash_inner: false,
        flash_outer: true,
      })
      .then(unwrap);
    $image(image);
  }
  async function setSize() {
    const _position = await api.conveyor.setTrackSize
      .mutate(1 + (programDef?.boardSize[1] ?? 100))
      .then(unwrap);
  }
  const { src } = useWebP(image);

  if (!programDef) {
    return <div>loading</div>;
  }

  return (
    <div className="grid grid-cols-[auto_1fr] gap-4 w-4xl">
      <CameraSidebar src={src} />
      <Card title={programDef.name}>
        <Descriptions
          items={[
            {
              label: "Description",
              children: `${programDef.description}`,
            },
            {
              label: "Board size",
              children: (
                <Button onClick={setSize} size="small" type="link">
                  {`${programDef.boardSize[0]} x ${programDef.boardSize[1]} mm`}
                </Button>
              ),
            },
            {
              label: "Last used",
              children: `${programDef.lastUsed}`,
            },
            {
              label: "Fiducials",
              children: (
                <div className="flex items-center flex-wrap">
                  {programDef.fiducials.map((coords, i) => (
                    <Button
                      key={i.toString()}
                      type="link"
                      size="small"
                      onClick={() => moveCapture(coords[0], coords[1])}
                    >
                      ({Math.round(coords[0])};{Math.round(coords[1])})
                    </Button>
                  ))}
                </div>
              ),
            },
          ]}
        />
      </Card>

      <div className="col-span-2">
        {components && (
          <ProgramTable
            program={programDef}
            isNew={() => false}
            getComponent={(id) => components[id]}
            onCoordsClick={async (x, y, rot) => {
              await movePoint(x, y);
            }}
          />
        )}
      </div>
    </div>
  );
}
