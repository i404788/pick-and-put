"use client";

import { UploadOutlined } from "@ant-design/icons";
import {
  Button,
  Card,
  Checkbox,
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
import { type JSX, useContext, useMemo, useState } from "react";
import type { CompDef, ProgramDef, ProgramDefComp } from "@/bindings";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap, useFn } from "@/lib/api";
import { assert } from "@/lib/assert";
import { uploadFile } from "@/lib/upload-file";
import { KicadPcbFile } from "@/pnp-lib/pick_and_put_lib";
import { ulid } from "ulid";
import { ProgramDefComponentsTree } from "../program-def-components-tree";

export const dynamic = 'force-dynamic'

export default function ProgramsPage() {
  const router = useRouter();
  const api = useContext(ApiContext);
  const [$msg, Context] = useMessage();

  const [invertPrimary, $invertPrimary] = useState<boolean>(false);
  const [svg, $svg] = useState<string>("");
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

    await Promise.all(compDefs.map((c) => api.db.compDefs.set.mutate(c.id, c).then(unwrap)));

    await api.db.programDefs.set.mutate(program.id, { ...program, kicadFilePath: path }).then(unwrap);

    $msg.success("Program created successfully");
    router.push(`/programs/${program.id}`);
  });

  function getComponent(uuid: string): CompDef {
    return compDefs.find((c) => c.id === uuid)!;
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

        const fileId = ulid();
        $file(file);

        const svg_url = URL.createObjectURL(new Blob([kicad.getSvg("F.Cu")], {type: 'image/svg+xml'}))
        $svg(svg_url)

        const kicadAllComps = kicad.getComponents();
        console.log(kicadAllComps.map(v => [v.x, v.y]))
        const kicadComps = kicadAllComps.filter((c) => !c.fiducial && !c.ignore);

        const footprintIds = kicadComps
          .map((c) => c.footprint_id)
          .filter((id, idx, arr) => arr.indexOf(id) === idx);

        const foundComps = await api.db.compDefs.findByFootprintIds
          .query(footprintIds)
          .then(unwrap);

        const mods: CompMod[] = [];
        const comps: ProgramDefComp[] = [];

        for (const requested of kicadComps) {
          const footprintId = requested.footprint_id;
          const value = requested.value?.trim();

          if (!foundComps[footprintId]) {
            const created: CompDef = {
              id: ulid(),
              name: requested.name,
              description: requested.description,
              kicadFootprint: footprintId,
              values: value ? [value] : [],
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

          if (!value) {
            continue;
          }

          if (!existing.values.includes(value)) {
            existing.values.push(value);
            mods.push({
              id: existing.id,
              type: "added-value",
              value,
            });
          }
        }

        console.log('comps', comps);
        $compDefs(Object.values(foundComps).filter((v) => !!v));
        $mods(mods);

        $program({
          id: ulid(),
          name: file.name,
          kicadFilePath: "unknown!",
          description: "",

          boardSize: [width, height],
          fiducials: kicad.findBestFiducials(invertPrimary),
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
        <Card className="max-w-6xl flex-1" title="Upload PCB file">
          <div className="max-w-xl mx-auto aspect-video">
            <Checkbox value={invertPrimary} onChange={(e) => $invertPrimary(e.target.checked)}> Invert primary fiducials </Checkbox>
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
          ]}
        />

        <img src={svg}></img>

        <div className="flex justify-end mt-4">
          <Button type="primary" loading={submitting} onClick={submit}>
            Submit
          </Button>
        </div>
      </Card>

      <Card size="small" title="Fiducials">
        <Table
          size="small"
          dataSource={program.fiducials}
          rowKey={(f) => `${f.name}-${f.x}-${f.y}`}
          pagination={false}
          columns={[
            {
              title: "Name",
              dataIndex: "name",
            },
            {
              title: "X",
              dataIndex: "x",
              render: (x: number) => x.toFixed(2),
              align: "right",
              width: 100,
            },
            {
              title: "Y",
              dataIndex: "y",
              render: (y: number) => y.toFixed(2),
              align: "right",
              width: 100,
            },
          ]}
        />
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
