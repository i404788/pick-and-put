use spart::geometry::{EuclideanDistance, Point2D};
use spart::kdtree::{KdPoint, KdTree};

fn main() {
  let mut kd: KdTree<Point2D<&'static str>> = KdTree::new();

  kd.insert(Point2D::new(00.0, 00.0, Some("hello"))).unwrap();
  kd.insert(Point2D::new(20.0, 00.0, None)).unwrap();
  kd.insert(Point2D::new(00.0, 20.0, None)).unwrap();
  kd.insert(Point2D::new(20.0, 20.0, None)).unwrap();

  let result = kd.knn_search::<EuclideanDistance>(&Point2D::new(10.0, 3.0, None), 4);

  dbg!(result);
}
