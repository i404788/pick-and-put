"use client";

import { StarFilled, UploadOutlined } from "@ant-design/icons";
import {
  Button,
  Card,
  Descriptions,
  Input,
  Table,
  Tag,
  Tree,
  type TreeDataNode,
  type UploadProps,
} from "antd";
import useMessage from "antd/es/message/useMessage";
import type { RcFile } from "antd/es/upload";
import Dragger from "antd/es/upload/Dragger";
import { useRouter } from "next/navigation";
import { JSX, useContext, useMemo, useState } from "react";
import { groupBy } from "remeda";
import type { CompDef, ProgramDef, ProgramDefComp } from "@/bindings";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap, useApiContext, useFn } from "@/lib/api";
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

  interface CompMod {
    // Component id
    id: string;
    type: "added-value" | "created";
    value?: string;
  }

  // Component modifications done
  const [mods, $mods] = useState<CompMod[]>([]);

  // All components referenced by this Kicad file
  const [compDefs, $compDefs] = useState<CompDef[]>([]);

  const { run: submit, running: submitting } = useFn(async () => {
    assert(file, "File must be defined");
    assert(program, "Program must be defined");

    const buff = await file.arrayBuffer();
    const u8a = new Uint8Array(buff);
    const path = await uploadFile(file.name, u8a);

    await Promise.all(compDefs.map((c) => api.db.components.put.mutate(c).then(unwrap)));

    await api.db.programDefs.put.mutate({ ...program, kicadFilePath: path }).then(unwrap);

    $msg.success("Program created successfully");
    router.push(`/programs/${program.id}`);
  });

  function getComponent(uuid: string): CompDef {
    return compDefs.find((c) => c.id === uuid)!;
  }

  function isNew(uuid: string): boolean {
    return !!compDefs.find((c) => c.id === uuid);
  }

  const props: UploadProps = {
    name: "file",
    accept: ".kicad_pcb",

    async action(file) {
      $file(undefined);
      $program(undefined);
      $compDefs([]);
      $mods([]);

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
        const kicadComps = kicadAllComps.filter((c) => !c.fiducial && !c.ignore);

        const footprintIds = kicadComps
          .map((c) => c.footprint_id)
          .filter((id, idx, arr) => arr.indexOf(id) === idx);

        const foundComps = await api.db.components.findByFootprintIds
          .query(footprintIds)
          .then(unwrap);

        const mods: CompMod[] = [];
        const comps: ProgramDefComp[] = [];

        for (const requested of kicadComps) {
          const footprintId = requested.footprint_id;
          const value = requested.value?.trim();

          if (!foundComps[footprintId]) {
            const created: CompDef = {
              id: self.crypto.randomUUID(),
              name: requested.name,
              description: requested.description,
              kicadFootprint: footprintId,
              values: [{ value }],
            };

            mods.push({
              id: created.id,
              type: "created",
              value,
            });

            foundComps[footprintId] = created;
          }

          const existing = foundComps[footprintId];
          comps.push({
            value,
            id: existing.id,
            x: requested.x ?? 0,
            y: requested.y ?? 0,
            angle: requested.angle ?? 0,
          });

          if (!requested.value) {
            continue;
          }

          if (existing?.values.some((v) => v.value === value)) {
            existing.values.push({ value });
            mods.push({
              id: existing.id,
              type: "added-value",
              value,
            });
          }
        }

        $compDefs(Object.values(foundComps));
        $mods(mods);

        const fiducials: [x: number, y: number][] = kicadAllComps
          .filter((c) => c.fiducial)
          .map((c) => [c.x ?? 0, c.y ?? 0]);

        $program({
          id: self.crypto.randomUUID(),
          name: file.name,
          kicadFilePath: "unknown!",
          description: "",

          fiducials: getBestFiducials(fiducials),
          boardSize: [width, height],
          components: comps,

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

      <Card title="Componenten">
        <ProgramDefComponentsTree
          program={program}
          getCompDef={getComponent}
          onCompDef={(comp) => {
            const mod = mods.find((m) => m.id === comp.id);
            if (mod) {
              return <Tag color="success">{mod.type}</Tag>;
            }

            return <></>;
          }}
        />
      </Card>

      {/* <ProgramTable program={program} isNew={isNew} getComponent={getComponent} /> */}
    </div>
  );
}

export function ProgramDefComponentsTree(props: {
  program: ProgramDef;
  getCompDef: (id: string) => CompDef;

  onCompDef?: (comp: CompDef) => JSX.Element;
  onCompDefValue?: (comp: CompDef, value: string) => JSX.Element;
  onCompDefPlacement?: (comp: CompDef, def: ProgramDefComp) => JSX.Element;
}) {
  const data: TreeDataNode[] = useMemo(() => {
    const mapped: Record<string, Record<string, TreeDataNode[]>> = {};
    for (const comp of props.program.components) {
      mapped[comp.id] ??= {};
      mapped[comp.id][comp.value ?? "default"] ??= [];
      mapped[comp.id][comp.value ?? "default"].push({
        key: `${comp.id}-${comp.x}-${comp.y}`,
        title: `${Math.round(comp.x)} ; ${Math.round(comp.y)} mm (${comp.angle ?? 0}°)`,
        isLeaf: true,
      });
    }

    return Object.entries(mapped).map(([id, values]) => {
      const children = Object.entries(values);
      const onlyChild = children.length === 1 ? children[0] : null;
      return {
        key: id,
        title: (
          <div className="flex gap-2">
            {props.getCompDef(id).name}
            <div className="flex-1"></div>

            {!!onlyChild && (
              <>
                <span className="text-gray-500">{onlyChild[0]}</span>
                <span className="text-gray-500">{onlyChild[1].length}x</span>
              </>
            )}

            <span className="text-gray-500"></span>

            {props.onCompDef?.(props.getCompDef(id))}
          </div>
        ),
        children:
          children.length > 1
            ? children.map(([value, placements]) => ({
                key: `${id}-${value}`,
                title: (
                  <div className="flex gap-2">
                    <span>{value}</span>
                    <div className="flex-1"></div>
                    <span className="text-gray-500">{placements.length}x</span>
                    {props.onCompDefValue?.(props.getCompDef(id), value)}
                  </div>
                ),
                children: placements,
              }))
            : children[0][1],
      };
    });
  }, props.program.components);

  return <Tree blockNode showLine treeData={data} />;
}
