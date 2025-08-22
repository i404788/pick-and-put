"use client";
import { Button, Cascader, Table, Tag } from "antd";
import useModal from "antd/es/modal/useModal";
import { useState } from "react";
import * as R from "remeda";
import { indexBy, uniqueBy } from "remeda";
import type { CompileComp, CompileProgramArgs, ProgramDefComp } from "@/bindings";
import { unwrap, useApiContext } from "@/lib/api";
import { repeat } from "@/lib/nozzles";
import { useApi } from "@/lib/use-api";
import type { ActiveProgramProps } from "./page";

export function ActiveProgramCompileComps({ $, send }: ActiveProgramProps) {
  const api = useApiContext();
  const [$modal, Context] = useModal();

  const requested = $.context.definition?.components ?? [];
  const assigned = $.context.compileArgs?.components ?? [];

  const { data: componentDefs } = useApi(async (defs: ProgramDefComp[]) => {
    const ids = uniqueBy(defs, (c) => c.id).map((c) => c.id);
    const components = await Promise.all(
      ids.map((id) => api.db.compDefs.get.query(id).then(unwrap)),
    );

    return indexBy(components, (c) => c.id);
  }, requested);

  const occupiedFeeders = assigned.filter((f) => f?.in === "Feeder").map((f) => f.feeder_id);

  function updateCompile(args: Partial<CompileProgramArgs>) {
    send({
      type: "set.compileArgs",
      ...args,
    });
  }

  function upsertComp(value: CompileComp) {
    updateCompile({
      components: [
        value,
        ...R.clone(assigned).filter(
          (c) => !(c.compDefId === value.compDefId && c.value === value.value),
        ),
      ],
    });
  }

  const [selected, $selected] = useState<{ id: string; value?: string }[]>([]);
  function ignoreSelected() {
    const current = R.clone(assigned).filter(
      (a) => !selected.some((b) => b.id === a.compDefId && b.value === a.value),
    );

    for (const sel of selected) {
      current.push({
        compDefId: sel.id,
        value: sel.value ?? null,
        in: "Ignore",
      });
    }

    updateCompile({ components: current });
    $selected([]);
  }

  if (!componentDefs) return null;

  return (
    <>
      {Context}

      <Table
        size="small"
        rowKey={(c) => c.id + c.value}
        rowSelection={{
          onChange: (_, entries) => {
            $selected(entries.map((c) => ({ id: c.id, value: c.value })));
          },
        }}
        pagination={false}
        dataSource={R.pipe(
          requested,
          R.uniqueBy((c) => c.id + c.value),
          R.map((c) => ({
            id: c.id,
            value: c.value,
            foundIn: assigned.find((a) => a.compDefId === c.id && a.value === c.value),
          })),
          R.sortBy((a) => componentDefs?.[a.id]?.name ?? a.id),
        )}
        columns={[
          {
            title: "ID",
            dataIndex: "id",
            render: (id) => componentDefs?.[id]?.name ?? "-",
            ellipsis: { showTitle: true },
          },
          {
            title: "ID",
            dataIndex: "value",
            // render: (value, v) => JSON.stringify(v.value),
          },
          {
            width: 100,
            title: "Where",
            dataIndex: "id",
            align: "center",
            filters: [
              {
                value: "feeders",
                text: "Feeders",
              },
              {
                value: "unassigned",
                text: "Unassigned",
              },
              {
                value: "ignored",
                text: "Ignored",
              },
            ],
            onFilter: (value, record) =>
              (value === "unassigned" && !record.foundIn) ||
              (value === "feeders" && record.foundIn?.in === "Feeder") ||
              (value === "ignored" && record.foundIn?.in === "Ignore"),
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
            width: 164,
            title: "",
            dataIndex: "id",
            render: (_id, comp) => (
              <Cascader
                size="small"
                showSearch
                style={{ width: "100%" }}
                disabled={!$.can({ type: "set.compileArgs" })}
                onChange={(path) => {
                  if (!path) {
                    return updateCompile({
                      components: assigned.filter(
                        (c) => !(c.compDefId === comp.id && c.value === comp.value),
                      ),
                    });
                  }

                  let placed: CompileComp = {
                    compDefId: comp.id,
                    value: comp.value ?? null,
                    in: "Ignore",
                  };

                  if (path[0].startsWith("feeder")) {
                    placed = {
                      ...placed,
                      in: "Feeder",
                      feeder_id: +path[1],
                    };
                  }

                  return upsertComp(placed);
                }}
                options={[
                  {
                    label: "Feeder Front",
                    value: "feeder-front",
                    children: repeat(33).map((n) => ({
                      // disabled: occupiedFeeders.includes(n),
                      label: `Feeder ${n}`,
                      value: n,
                    })),
                  },
                  {
                    label: "Feeder Back",
                    value: "feeder-back",
                    children: repeat(33).map((n) => ({
                      // disabled: occupiedFeeders.includes(n),
                      label: `Feeder ${n + 33}`,
                      value: 33 + n,
                    })),
                  },
                  {
                    label: "Do not place",
                    value: "Ignore",
                  },
                ]}
              />
            ),
          },
        ]}
      />

      <div className="flex grap-2">
        <Button
          color="red"
          variant="text"
          disabled={!selected.length}
          onClick={() => ignoreSelected()}
        >
          Do not place {selected.length}
        </Button>
      </div>
    </>
  );
}
