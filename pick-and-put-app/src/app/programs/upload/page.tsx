"use client";

import { StarFilled, UploadOutlined } from "@ant-design/icons";
import { Button, Card, Descriptions, Input, Table, Tag, type UploadProps } from "antd";
import useMessage from "antd/es/message/useMessage";
import type { RcFile } from "antd/es/upload";
import Dragger from "antd/es/upload/Dragger";
import { useRouter } from "next/navigation";
import { useContext, useMemo, useState } from "react";
import { groupBy } from "remeda";
import type { Component, ProgramDef, ProgramDefComponent } from "@/bindings";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap, useFn } from "@/lib/api";
import { assert } from "@/lib/assert";
import { uploadFile } from "@/lib/upload-file";
import { KicadPcbFile } from "@/pnp-lib/pick_and_put_lib";

function getBestFiducials(all: [x: number, y: number][]): [x: number, y: number][] {
  if (all.length < 4) return all;
  let topleft = all[0];
  let topright = all[0];
  let bottomleft = all[0];
  let bottomright = all[0];

  for (const [x, y] of all) {
    if (x < topleft[0] && y < topleft[1]) topleft = [x, y];
    if (x > topright[0] && y < topright[1]) topright = [x, y];
    if (x < bottomleft[0] && y > bottomleft[1]) bottomleft = [x, y];
    if (x > bottomright[0] && y > bottomright[1]) bottomright = [x, y];
  }

  return [topleft, topright, bottomleft, bottomright];
}

export default function ProgramsPage() {
  const router = useRouter();
  const api = useContext(ApiContext);
  const [$msg, Context] = useMessage();

  const [file, $file] = useState<RcFile>();
  const [program, $program] = useState<ProgramDef>();

  const [newComps, $newComps] = useState<Component[]>([]);
  const [oldComps, $oldComps] = useState<Component[]>([]);

  const { run: submit, running: submitting } = useFn(async () => {
    assert(file, "File must be defined");
    assert(program, "Program must be defined");

    const buff = await file.arrayBuffer();
    const u8a = new Uint8Array(buff);
    const path = await uploadFile(file.name, u8a);

    await Promise.all(newComps.map((c) => api.db.components.put.mutate(c).then(unwrap)));

    await api.db.programDefs.put.mutate({ ...program, kicadFilePath: path }).then(unwrap);

    $msg.success("Program created successfully");
    router.push(`/programs/${program.id}`);
  });

  function getComponent(uuid: string): Component {
    return newComps.find((c) => c.id === uuid) ?? oldComps.find((c) => c.id === uuid)!;
  }

  function isNew(uuid: string): boolean {
    return !!newComps.find((c) => c.id === uuid);
  }

  // const kicadsrc = useMemo(() => {
  //   if (!file) return undefined;
  //   const u8a = Uint8Array.from(file.data);
  //   const blob = new Blob([u8a], { type: "application/kicad_pcb" });
  //   return URL.createObjectURL(blob);
  // }, [file]);

  const props: UploadProps = {
    name: "file",
    accept: ".kicad_pcb",

    async action(file) {
      $file(undefined);
      $program(undefined);
      $newComps([]);
      $oldComps([]);

      try {
        console.log("Processing file:", file);
        const buff = await file.arrayBuffer();
        const u8a = new Uint8Array(buff);
        const kicad = new KicadPcbFile(file.name, u8a);

        const width = kicad.boardWidth;
        const height = kicad.boardHeight;

        const fileId = self.crypto.randomUUID();
        $file(file);

        const kicadAllComps = kicad.getComponents();
        console.log(kicadAllComps.map((c) => c.toJSON()));
        const kicadComps = kicadAllComps.filter((c) => !c.fiducial && !c.ignore);

        const footprintIds = kicadComps
          .map((c) => c.footprint_id)
          .filter((id, idx, arr) => arr.indexOf(id) === idx);

        const foundComps = await api.db.components.findByFootprintIds
          .query(footprintIds)
          .then(unwrap);

        $oldComps(Object.values(foundComps).filter((c) => !!c));

        const components: ProgramDefComponent[] = [];
        for (const comp of kicadComps) {
          if (foundComps[comp.footprint_id]) {
            components.push({
              id: foundComps[comp.footprint_id]!.id,
              x: comp.x ?? 0,
              y: comp.y ?? 0,
              rotation: comp.angle ?? 0,
            });
          } else {
            const newComp: Component = {
              id: self.crypto.randomUUID(),
              kicadFootprint: comp.footprint_id,
              name: comp.name,
              value: comp.value,
              description: comp.description,
            };

            $newComps((prev) => [...prev, newComp]);
            foundComps[comp.footprint_id] = newComp;
          }
        }

        const fiducials: [x: number, y: number][] = kicadAllComps
          .filter((c) => c.fiducial)
          .map((c) => [c.x ?? 0, c.y ?? 0]);

        console.log("Fiducials:", fiducials, components);

        $program({
          id: self.crypto.randomUUID(),
          name: file.name,
          kicadFilePath: "unknown!",
          description: "",

          fiducials: getBestFiducials(fiducials),
          boardSize: [width, height],
          components,

          createdAt: new Date().toISOString(),
        });
        return "";
      } catch (error) {
        console.error("Error processing file:", error);
        $msg.error(`Error processing file: ${error}`);
        throw error;
      }
    },
  };

  if (!program) {
    return (
      <div className="flex justify-center">
        {Context}
        <Card className="max-w-6xl flex-1" title="Create Components">
          <div className="max-w-xl mx-auto aspect-video">
            <Dragger {...props}>
              <p className="ant-upload-drag-icon">
                <UploadOutlined />
              </p>
              <p className="ant-upload-text">
                Click or drag file to this area to upload your Kicad PCB file
              </p>
            </Dragger>
          </div>
        </Card>
      </div>
    );
  }

  return (
    <div className="grid gap-4">
      {Context}

      <Card className="min-w-2xl">
        <Descriptions
          title="New program"
          items={[
            {
              label: "Name",
              children: (
                <Input
                  size="small"
                  value={program.name}
                  onChange={(e) => $program({ ...program, name: e.target.value })}
                />
              ),
            },
            {
              label: "Description",
              children: (
                <Input.TextArea
                  size="small"
                  value={program.description}
                  onChange={(e) => $program({ ...program, description: e.target.value })}
                />
              ),
              span: 2,
            },
            {
              label: "KicadFile",
              children: file?.name,
            },
            {
              label: "Size",
              children: `${program.boardSize.map((v) => v.toFixed(2)).join(" x ")} mm`,
            },
            {
              label: "Feducials",
              children: `${program.fiducials.length}x`,
            },
          ]}
        />

        <div className="flex justify-end mt-4">
          <Button type="primary" loading={submitting} onClick={submit}>
            Submit
          </Button>
        </div>
      </Card>

      <ProgramTable program={program} isNew={isNew} getComponent={getComponent} />
    </div>
  );
}

export interface ProgramTableProps {
  program: ProgramDef;
  isNew: (uuid: string) => boolean;
  getComponent: (uuid: string) => Component;
  onCoordsClick?: (x: number, y: number, rot: number) => void;
}

export function ProgramTable(props: ProgramTableProps) {
  interface DataType {
    key: string;
    name: string;
    value?: string;
    isNew: boolean;
    component: Component;
    footprintId?: string;
    children: Array<{ key: string; x: number; y: number; rotation?: number }>;
  }

  const data = useMemo(() => {
    const components = props.program.components.map((c) => ({
      ...c,
      ...props.getComponent(c.id),
    }));

    const data: DataType[] = [];
    const grouped = groupBy(components, (d) => String(`${d.kicadFootprint} - ${d.value}`));
    for (const key in grouped) {
      const placements = grouped[key];
      const component = placements[0];
      data.push({
        key: key,
        name: `${component.name} - ${component.value}`,
        component: component,
        footprintId: component.kicadFootprint,
        isNew: props.isNew(component.id),
        children: placements.map((p) => ({
          key: `${key}-${p.x}-${p.y}`,
          x: p.x ?? 0,
          y: p.y ?? 0,
          rotation: p.rotation ?? 0,
        })),
      });
    }

    return data;
  }, [props.program.components]);

  return (
    <Table
      size="small"
      dataSource={data}
      columns={[
        {
          title: "Components",
          dataIndex: "name",
        },
        {
          title: "Place",
          dataIndex: "x",
          render: (x, comp) =>
            comp.x ? (
              <Button
                size="small"
                type="link"
                disabled={!props.onCoordsClick}
                onClick={() => props.onCoordsClick?.(x, comp.y, comp.rotation)}
              >
                {x.toFixed(2)} x {comp.y.toFixed(2)} mm ({comp.rotation ?? 0}°)
              </Button>
            ) : (
              `${comp.children.length}x`
            ),
          onCell: (comp) =>
            comp.children ? { colSpan: 1 } : { colSpan: 2, style: { fontSize: "0.8em" } },
        },
        {
          title: "",
          dataIndex: "isNew",
          align: "center",
          render: (x, comp) =>
            comp.isNew && (
              <Tag icon={<StarFilled />} color="success">
                New
              </Tag>
            ),
          onCell: (comp) => (comp.children ? { colSpan: 1 } : { colSpan: 0 }),
        },
      ]}
    />
  );
}
