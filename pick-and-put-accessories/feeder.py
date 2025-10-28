# %%

# %pip install git+https://github.com/gumyr/bd_warehouse

# The markers "# %%" separate code blocks for execution (cells) 
# Press shift-enter to exectute a cell and move to next cell
# Press ctrl-enter to exectute a cell and keep cursor at the position
# For more details, see https://marketplace.visualstudio.com/items?itemName=ms-toolsai.jupyter

# %%

from bd_warehouse.thread import (
    AcmeThread,
    IsoThread,
    MetricTrapezoidalThread,
    PlasticBottleThread,
    Thread,
)
from build123d import *
from ocp_vscode import *
from dataclasses import dataclass

# %%
# Builder mode

@dataclass
class FeederSpec:
    # Constants
    # TODO: measure all
    seeking_pin_offset: tuple[float, float] = (6, 10)
    seeking_pin_pitch: float = 30
    seeking_pin_radius: float = 4 
    seeking_pin_length: float = 8
    length: float = 100
    height: float = 50

    # Parameters
    tape_width: float = 8
    

    def feeder_width(self) -> float:
        return self.tape_width + 4


spec = FeederSpec()


with BuildPart() as feeder_body:
    Box(spec.feeder_width(), spec.length, spec.height)

    # Seeking pins
    bottomf = feeder_body.faces().sort_by(Axis.Z)[0]
    
    locatorAxis = Axis((0, 0, 0), (-1, -1, -1)) # Front-Left-Bottom corner
    corner_loc = bottomf.vertices().sort_by(locatorAxis)[0]
    with BuildSketch(bottomf) as btm:
        front_edge_y = spec.length/2
        with Locations((corner_loc.X - spec.seeking_pin_offset[0], corner_loc.Y-spec.seeking_pin_offset[1]), 
            (corner_loc.X - spec.seeking_pin_offset[0], corner_loc.Y - spec.seeking_pin_offset[1] - spec.seeking_pin_pitch)):
            Circle(spec.seeking_pin_radius)
    extrude(amount=spec.seeking_pin_length)
    extruded_edges = feeder_body.edges(Select.LAST)
    chamfer(extruded_edges.group_by(Axis.Z)[0], length=2)
    fillet(extruded_edges.group_by(Axis.Z)[-1], radius=0.5)

    # DIN-rail
    backf = Plane(feeder_body.faces().sort_by(Axis.Y)[-1]).rotated((0, 0, 90))
    with BuildSketch(backf.offset(-spec.feeder_width()/2)) as din_rail_cross:
        outer_len = 35
        inner_len = 27
        bend_radius = 0.8
        height = 7.5
        thickness = 1
        with BuildLine() as profile:
            FilletPolyline(
                (0, 0), (inner_len / 2, 0), (inner_len / 2, height), (outer_len/2,height), radius=bend_radius
            )
            offset(amount=thickness, side=Side.LEFT)
        make_face()
        mirror(about=Plane.YZ)
    extrude(amount=spec.feeder_width())



    # topf = ex35.faces().sort_by(Axis.Z)[-1]
    # with BuildSketch(topf) as ex35_sk:
    #     SlotCenterToCenter(width / 2, 10)
    #     with BuildLine(mode=Mode.PRIVATE) as ex35_ln:
    #         RadiusArc((-width / 2, 0), (0, width / 2), radius=width / 2)
    #     SlotArc(arc=ex35_ln.edges()[0], height=thickness, rotation=0)
    #     with BuildLine(mode=Mode.PRIVATE) as ex35_ln2:
    #         RadiusArc((0, -width / 2), (width / 2, 0), radius=-width / 2)
    #     SlotArc(arc=ex35_ln2.edges()[0], height=thickness, rotation=0)
    # extrude(amount=-thickness, mode=Mode.SUBTRACT)


# iso_external = IsoThread(
#     major_diameter=6 * MM,
#     pitch=1 * MM,
#     length=4.5 * MM,
#     external=True,
#     end_finishes=("square", "square"),
#     hand="right",
# )
# external_core = Cylinder(
#     iso_external.root_radius,
#     iso_external.length,
#     align=(Align.CENTER, Align.CENTER, Align.MIN),
# )

show(feeder_body, axes=True, axes0=True, grid=(True, True, True), transparent=True)

# %%
# Algebra mode

# b2 = Box(1,2,3)
# b2 = fillet(b2.edges(), 0.1)

# show(b2, axes=True, axes0=True, grid=(True, True, True), transparent=True)

# %%

