"use client";
import { DownOutlined } from "@ant-design/icons";
import { Button, Cascader, Dropdown, Empty, Table, Tag } from "antd";
import { ComponentProps, use, useState } from "react";
import * as R from "remeda";
import type { ActiveRunCompileArgs, CompileComp, NozzleDef, ProgramDef } from "@/bindings";
import { useApiContext } from "@/lib/api";
import { NOZZLE_AMOUNT, repeat } from "@/lib/nozzles";
import { useApi } from "@/lib/use-api";
import { ActiveNozzleCard } from "../../nozzles/active-nozzle-card";

export function RunStartNozzles(props: {
  program?: ProgramDef;
  value: ActiveRunCompileArgs;
  setValue: (value: ActiveRunCompileArgs) => void;
}) {
  const api = useApiContext();
  const { data: nozzles, reload: reloadNozzles } = useApi(api.db.nozzleDefs.getAll);
  const { data: attached, reload: reloadAttached } = useApi(api.nozzle.getAttached);
  const { data: components, reload: reloadComponents } = useApi(api.db.compDefs.getAll);

  const reload = () => Promise.all([reloadNozzles(), reloadAttached(), reloadComponents()]);

  const placed = R.pipe(
    props.program?.components ?? [],
    R.filter((p) => props.value.components.some((c) => c.in === "Feeder" && c.compDefId === p.id)),
    R.map((c) => components?.find((comp) => comp.id === c.id)),
    R.filter((c) => !!c),
  );

  function getHits(current: NozzleDef | undefined): number {
    if (!current || !props.program) return 0;

    const sameNozzles = Object.values(attached ?? {}).filter((n) => !!n && n.id === current.id);

    const picked = R.pipe(
      placed,
      R.filter(
        (c) =>
          !c.allowedNozzleIds ||
          c.allowedNozzleIds.length === 0 ||
          c.allowedNozzleIds.includes(current.id),
      ),
    );

    return Math.ceil(sameNozzles.length / picked.length);
  }

  return (
    <div className="grid gap-4">
      <div className="grid grid-cols-4 gap-4 w-[95%]">
        {repeat(NOZZLE_AMOUNT / 2).map((nozzleId) => (
          <RunNozzleCard
            key={nozzleId}
            nozzles={nozzles}
            nozzleId={nozzleId}
            attached={attached?.[nozzleId]}
            reload={reload}
            hits={getHits(attached?.[nozzleId])}
          />
        ))}
      </div>

      <div className="grid grid-cols-4 gap-4 w-[95%] ml-[5%]">
        {repeat(NOZZLE_AMOUNT / 2)
          .map((n) => n + NOZZLE_AMOUNT / 2)
          .map((nozzleId) => (
            <RunNozzleCard
              key={nozzleId}
              nozzles={nozzles}
              nozzleId={nozzleId}
              attached={attached?.[nozzleId]}
              reload={reload}
              hits={getHits(attached?.[nozzleId])}
            />
          ))}
      </div>
    </div>
  );
}

function RunNozzleCard(props: { hits: number } & ComponentProps<typeof ActiveNozzleCard>) {
  let className = "text-gray-600";
  if (props.hits > 200) className = "text-red-600 font-bold";
  if (props.hits > 100) className = "text-yellow-600";
  if (props.hits > 1) className = "text-green-600";

  return (
    <ActiveNozzleCard
      key={props.nozzleId}
      nozzles={props.nozzles}
      nozzleId={props.nozzleId}
      attached={props.attached}
      reload={props.reload}
    >
      <div className={`pl-[11px] ${className}`}>
        <div>Hits: {props.hits}</div>
      </div>
    </ActiveNozzleCard>
  );
}
