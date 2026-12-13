Title: Fluids flow through full faces of waterlogged blocks (stairs, slabs)

Edition: Java. Server version: found on 0.2.2+26.3, code unchanged on master (26.4).

Bug description & expected behavior:

Water inside a waterlogged stair flows out through the stair's tall back side, and water in a waterlogged top slab flows down through its bottom. In vanilla the full face blocks the flow.

Vanilla `FlowingFluid.canPassThroughWall` compares the collision shapes of the source and target block and refuses the flow when either is a full block or when `Shapes.mergedFaceOccludes` says the two faces together close the gap. It is checked when spreading sideways and down and when reading neighbouring fluids in `getNewLiquid`. Pumpkin's fluid code (`flowing_trait.rs`, `pathfinder.rs`) only asks `physics::can_be_replaced` about the target and never looks at the face between the two blocks.

Steps to reproduce:
1. Place an oak stair, waterlog it with a water bucket.
2. Water flows out of every side, including the tall back.

What we did on our server, for reference: in `get_spread` and `try_flow`, refuse the flow when `source.is_side_solid(direction)` or `target.is_side_solid(direction.opposite())`. It fixes stairs and slabs, but it is not `mergedFaceOccludes` (two half faces that close the gap together still let water through) and it does not cover the `getNewLiquid` reads.
