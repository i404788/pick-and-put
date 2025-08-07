"use client";
import { CloseOutlined } from "@ant-design/icons";
import {
  Avatar,
  Button,
  Card,
  Descriptions,
  Dropdown,
  InputNumber,
  Result,
  Select,
  Table,
  Tag,
} from "antd";
import { use, useState } from "react";
import { indexBy, uniqueBy } from "remeda";
import type { CompileProgramComponentIn, ProgramDefComponent } from "@/bindings";
import { ImageRefImage } from "@/components/image-ref-image";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap, useApiContext } from "@/lib/api";
import { NOZZLE_AMOUNT, repeat } from "@/lib/nozzles";
import { useApi } from "@/lib/use-api";
import type { ActiveProgramProps } from "./page";

export function ActiveProgramCompile({ $, send }: ActiveProgramProps) {
  const api = $.context.api;

  const [defId, $defId] = useState<string>();
  const [amount, $amount] = useState<number>(1);

  const { data: programs } = useApi(async () => {
    const ids = await api.db.programDefs.ids.query().then(unwrap);
    const list = ids.map((id) => api.db.programDefs.get.query(id).then(unwrap));
    return Promise.all(list);
  });

  if ($.matches({ compile: "compile-error" })) {
    return (
      <Result
        status="500"
        title="Compiling failed"
        subTitle={
          "data" in $.context.error
            ? $.context.error.data
            : JSON.stringify($.context.error ?? "An unknown error occurred.")
        }
        extra={
          <Button type="primary" onClick={() => send({ type: "back" })}>
            Back
          </Button>
        }
      />
    );
  }

  if ($.matches({ compile: "choose" })) {
    return (
      <Card className="w-2xl">
        <Descriptions
          title="Startup"
          column={2}
          items={[
            {
              label: "Program",
              children: (
                <Select
                  size="small"
                  style={{ width: "100%" }}
                  value={defId}
                  onChange={$defId}
                  options={programs?.map((p) => ({ label: p.name, value: p.id })) ?? []}
                />
              ),
            },
            {
              label: "Amount",
              children: (
                <InputNumber
                  size="small"
                  value={amount}
                  onChange={(v) => $amount(v ?? 1)}
                  min={1}
                  max={1000}
                  step={1}
                />
              ),
            },
          ]}
        />

        <div className="flex justify-end mt-2">
          <Button
            type="primary"
            disabled={!$.can({ type: "next", id: defId, amount })}
            onClick={() => send({ type: "next", id: defId!, amount })}
          >
            Next
          </Button>
        </div>
      </Card>
    );
  }

  if ($.matches({ compile: "overview" })) {
    return (
      <div className="grid gap-4 w-2xl">
        <Card>
          <Descriptions
            title="Compile Overview"
            items={[
              { label: "Program", children: $.context.definition?.name },
              { label: "Placements", children: $.context.definition?.components.length },
              { label: "Fiducials", children: $.context.definition?.fiducials.length },
              { label: "Boards requested", children: $.context.amount! },
            ]}
          />
          <div className="flex justify-end mt-2">
            <Button
              type="primary"
              disabled={!$.can({ type: "compile" })}
              onClick={() => send({ type: "compile" })}
            >
              Compile
            </Button>
          </div>
        </Card>

        <AssignedNozzles
          nozzles={$.context.nozzles!}
          onChange={(nr, nozzleDefId) => send({ type: "set.nozzle", nr, nozzleDefId })}
          disabled={!$.can({ type: "set.nozzle" })}
        />

        <AssignedComponents $={$} send={send} />
      </div>
    );
  }

  return <pre>{JSON.stringify($.value, null, 2)}</pre>;
}

function AssignedComponents(props: {
  $: ActiveProgramProps["$"];
  send: ActiveProgramProps["send"];
}) {
  const { $, send } = props;
  const api = useApiContext();
  const found = $.context.assigned ?? {};
  const placing = $.context.definition?.components ?? [];

  const { data: componentDefs } = useApi(async (defs: ProgramDefComponent[]) => {
    const ids = uniqueBy(defs, (c) => c.id).map((c) => c.id);
    const components = await Promise.all(
      ids.map((id) => api.db.components.get.query(id).then(unwrap)),
    );

    return indexBy(components, (c) => c.id);
  }, placing);

  function markFound(id: string, placed: CompileProgramComponentIn) {
    send({ type: "assign.component", id, placed });
  }

  if (!componentDefs) return null;

  return (
    <Table
      size="small"
      rowKey="id"
      footer={() => (
        <div>
          <Button
            size="small"
            disabled={!$.can({ type: "ignore.unassigned" })}
            onClick={() => send({ type: "ignore.unassigned" })}
            variant="filled"
            color="red"
          >
            Ignore unassigned
          </Button>
        </div>
      )}
      dataSource={uniqueBy(placing ?? [], (c) => c.id).map((requested) => ({
        ...requested,
        def: componentDefs[requested.id],
        foundIn: found[requested.id],
      }))}
      columns={[
        {
          title: "ID",
          dataIndex: "id",
          render: (id) => componentDefs?.[id]?.name ?? "-",
        },
        {
          title: "Where",
          dataIndex: "id",
          align: "center",
          render: (_id, comp) => {
            if (!comp.foundIn) {
              return <Tag color="red">Unassigned</Tag>;
            }
            if (comp.foundIn.in === "Ignore") {
              return <Tag color="default">Ignored</Tag>;
            }

            if (comp.foundIn.in === "Feeder") {
              return <Tag color="success">Feeder {comp.foundIn.feeder_id}</Tag>;
            }

            if (comp.foundIn.in === "Tray") {
              return <Tag color="info">Tray {comp.foundIn.tray_id}</Tag>;
            }
          },
        },
        {
          title: "",
          dataIndex: "id",
          render: (_id, comp) => (
            <Dropdown
              disabled={!$.can({ type: "assign.component" })}
              menu={{
                items: [
                  {
                    key: "feeder-front",
                    label: "Feeder front",
                    children: repeat(30).map((n) => ({
                      key: `feeder-${n}`,
                      label: `Feeder ${n}`,
                      onClick: () =>
                        markFound(comp.id, {
                          in: "Feeder",
                          feeder_id: n,
                          params_id: comp.def.feederParamId ?? null,
                        }),
                    })),
                  },
                  {
                    key: "feeder-back",
                    label: "Feeder back",
                    children: repeat(30).map((n) => ({
                      key: `feeder-${n + 30}`,
                      label: `Feeder ${n + 30}`,
                      onClick: () =>
                        markFound(comp.id, {
                          in: "Feeder",
                          feeder_id: n + 30,
                          params_id: comp.def.feederParamId ?? null,
                        }),
                    })),
                  },
                  {
                    key: "assign-ignore",
                    label: "Do not place",
                    onClick: () =>
                      markFound(comp.id, {
                        in: "Ignore",
                      }),
                  },
                ],
              }}
            >
              <Button disabled={!$.can({ type: "assign.component" })} type="link">
                Assign
              </Button>
            </Dropdown>
          ),
        },
      ]}
    />
  );
}

function AssignedNozzles(props: {
  nozzles: Record<number, string>;
  onChange: (nr: number, nozzleDef: string) => void;
  disabled?: boolean;
}) {
  const api = use(ApiContext);
  const { data: assigned } = useApi(
    async (nozzles: Record<number, string>) =>
      Promise.all(
        repeat(NOZZLE_AMOUNT).map(async (nr) => ({
          nr,
          def: nozzles[nr] ? await api.db.nozzleDefs.get.query(nozzles[nr]).then(unwrap) : null,
        })),
      ),
    props.nozzles,
  );

  const { data: allDefs } = useApi(async () => {
    const ids = await api.db.nozzleDefs.ids.query().then(unwrap);
    return Promise.all(ids.map((id) => api.db.nozzleDefs.get.query(id).then(unwrap)));
  });

  return (
    <Card title="Nozzles">
      <div className="grid grid-cols-8 gap-4">
        {assigned?.map((nozzle) => (
          <div key={nozzle.nr} className="flex flex-col items-center gap-1">
            {nozzle.def ? (
              <Avatar
                key={nozzle.def.image.id}
                src={<ImageRefImage ref={nozzle.def.image} className="w-16 h-16 object-cover" />}
              />
            ) : (
              <Avatar icon={<CloseOutlined />} className="bg-red-300!" />
            )}

            {/* <span className="text-sm">Nozzle {nozzle.nr}</span> */}
            <span className="text-xs text-gray-500 flex-1">{nozzle.def?.name ?? "None"}</span>

            <Dropdown
              disabled={props.disabled}
              menu={{
                items: allDefs?.map((def) => ({
                  key: def.id,
                  label: def.name,
                  onClick: () => props.onChange(nozzle.nr, def.id),
                })),
              }}
            >
              <Button disabled={props.disabled} type="link">
                Assign
              </Button>
            </Dropdown>
          </div>
        ))}
      </div>
    </Card>
  );

  // return (
  //   <Table
  //     size="small"
  //     dataSource={assigned}
  //     columns={[
  //       {
  //         title: "Nr.",
  //         dataIndex: "nr",
  //         width: 32,
  //       },
  //       {
  //         title: "",
  //         dataIndex: ["def", "image"],
  //         render: (img, nozzle) => (
  //           <div className="flex gap-2 items-center">
  //             <Avatar src={<ImageRefImage ref={img} className="w-16 h-16 object-cover" />} />
  //             {nozzle.def?.name}
  //           </div>
  //         ),
  //       },
  //       {
  //         title: "",
  //         dataIndex: "nr",
  //         align: "center",
  //         width: 100,
  //         render: (nr) => (
  //           <Dropdown
  //             disabled={props.disabled}
  //             menu={{
  //               items: allDefs?.map((def) => ({
  //                 key: def.id,
  //                 label: def.name,
  //                 onClick: () => props.onChange(nr, def.id),
  //               })),
  //             }}
  //           >
  //             <Button disabled={props.disabled} type="link">
  //               Assign
  //             </Button>
  //           </Dropdown>
  //         ),
  //       },
  //     ]}
  //   />
  // );
}
