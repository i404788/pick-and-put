import { ProgramDef, CompDef, ProgramDefComp } from "@/bindings";
import { TreeDataNode, Tree } from "antd";
import { JSX, useMemo } from "react";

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
