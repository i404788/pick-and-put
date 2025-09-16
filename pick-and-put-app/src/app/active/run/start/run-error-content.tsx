import { Tag } from "antd";
import { PnpError } from "@/bindings";

export function RunErrorContent({ error }: { error: PnpError }) {
  let title = <span>{error.kind}</span>;
  let content = <pre>{JSON.stringify("message" in error ? error.message : error, null, 2)}</pre>;

  if (error.kind === "MissingNozzle") {
    if (error.message.allowed === null) {
      title = <span>Missing nozzles</span>;

      content = (
        <div>
          Either you have no nozzles attached or the attached nozzles are unable to reach the
          required feeders.
          <div>
            Component with value: <Tag>{error.message.value}</Tag>
          </div>
        </div>
      );
    } else {
      title = (
        <span>
          Missing <u>required</u> nozzle
        </span>
      );

      content = (
        <div>
          You're missing a required nozzle for <Tag>{error.message.value}</Tag>.
          <br />
          Required:
          {error.message.allowed.map((a) => (
            <Tag key={a}>{a}</Tag>
          ))}
        </div>
      );
    }
  }

  return (
    <div className="mt-[-4px]">
      <div className="font-bold text-xl mb-2">{title}</div>
      {content}
    </div>
  );
}
