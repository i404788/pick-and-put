"use client";
import { CloseOutlined } from "@ant-design/icons";
import { Avatar, Button, Card, Dropdown } from "antd";
import { ImageEntryComp } from "@/components/image-ref-image";
import { unwrap } from "@/lib/api";
import { assert } from "@/lib/assert";
import { NOZZLE_AMOUNT, repeat } from "@/lib/nozzles";
import { useApi } from "@/lib/use-api";
import type { ActiveProgramProps } from "./oldpage";

export function ActiveProgramCompileNozzles({ $, send }: ActiveProgramProps) {
  const { api, compileArgs } = $.context;

  const { data: assigned } = useApi(
    async (nozzles?: Record<number, string | undefined>) =>
      Promise.all(
        repeat(NOZZLE_AMOUNT).map(async (nr) => ({
          nr,
          def: nozzles?.[nr] ? await api.db.nozzleDefs.get.query(nozzles[nr]).then(unwrap) : null,
        })),
      ),

    compileArgs?.nozzles,
  );

  const { data: allDefs } = useApi(async () => {
    const ids = await api.db.nozzleDefs.ids.query().then(unwrap);
    return Promise.all(ids.map((id) => api.db.nozzleDefs.get.query(id).then(unwrap)));
  });

  function onChange(nr: number, id: string | null) {
    assert(compileArgs, "Compile arguments are not set");

    const nozzles = { ...compileArgs.nozzles, [nr]: id };

    if (id === null) {
      delete nozzles[nr];
    }

    send({
      type: "set.compileArgs",
      nozzles,
    });
  }

  return (
    <Card title="Nozzles">
      <div className="grid grid-cols-8 gap-4">
        {assigned?.map((nozzle) => (
          <div key={nozzle.nr} className="flex flex-col items-center gap-1">
            {nozzle.def ? (
              <Avatar
                key={nozzle.def.image}
                src={
                  <ImageEntryComp entryId={nozzle.def.image} className="w-16 h-16 object-cover" />
                }
              />
            ) : (
              <Avatar icon={<CloseOutlined />} className="bg-red-300!" />
            )}

            {/* <span className="text-sm">Nozzle {nozzle.nr}</span> */}
            <span className="text-xs text-gray-500 flex-1">{nozzle.def?.name ?? "None"}</span>

            <Dropdown
              disabled={!$.can({ type: "set.compileArgs" })}
              menu={{
                items: [
                  ...(allDefs ?? []).map((def) => ({
                    key: def.id,
                    label: def.name,
                    onClick: () => onChange(nozzle.nr, def.id),
                  })),
                  {
                    key: "none",
                    label: "None",
                    onClick: () => onChange(nozzle.nr, null),
                  },
                ],
              }}
            >
              <Button disabled={!$.can({ type: "set.compileArgs" })} type="link">
                Assign
              </Button>
            </Dropdown>
          </div>
        ))}
      </div>
    </Card>
  );
}
