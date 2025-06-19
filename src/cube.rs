use crate::hittable::{HitRecord, Hittable};
use crate::material::Material;
use crate::rays::Ray;
use crate::vec3::{Point3, Vec3};
use std::rc::Rc;

pub struct Cube {
    min: Point3,
    max: Point3,
    mat: Rc<dyn Material>,
}

impl Cube {
    pub fn new(min: Point3, max: Point3, mat: Rc<dyn Material>) -> Cube {
        Cube { min, max, mat }
    }
}

impl Hittable for Cube {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        let mut t0 = t_min;
        let mut t1 = t_max;

        for i in 0..3 {
            let (min_val, max_val, origin, direction) = match i {
                0 => (
                    self.min.x(),
                    self.max.x(),
                    r.origin().x(),
                    r.direction().x(),
                ),
                1 => (
                    self.min.y(),
                    self.max.y(),
                    r.origin().y(),
                    r.direction().y(),
                ),
                2 => (
                    self.min.z(),
                    self.max.z(),
                    r.origin().z(),
                    r.direction().z(),
                ),
                _ => unreachable!(),
            };

            let inv_d = 1.0 / direction;
            let mut t_near = (min_val - origin) * inv_d;
            let mut t_far = (max_val - origin) * inv_d;

            if inv_d < 0.0 {
                std::mem::swap(&mut t_near, &mut t_far);
            }

            t0 = if t_near > t0 { t_near } else { t0 };
            t1 = if t_far < t1 { t_far } else { t1 };

            if t0 > t1 {
                return false;
            }
        }

        if t0 < t_min && t1 > t_max {
            return false;
        }

        let t = if t0 > t_min { t0 } else { t1 };
        if t < t_min || t > t_max {
            return false;
        }

        let p = r.at(t);
        let mut normal = Vec3::default();

        let epsilon = 1e-5;
        let diff_min = p - self.min;
        let diff_max = p - self.max;

        if diff_min.x().abs() < epsilon {
            normal = Vec3::new(-1.0, 0.0, 0.0);
        } else if diff_max.x().abs() < epsilon {
            normal = Vec3::new(1.0, 0.0, 0.0);
        } else if diff_min.y().abs() < epsilon {
            normal = Vec3::new(0.0, -1.0, 0.0);
        } else if diff_max.y().abs() < epsilon {
            normal = Vec3::new(0.0, 1.0, 0.0);
        } else if diff_min.z().abs() < epsilon {
            normal = Vec3::new(0.0, 0.0, -1.0);
        } else if diff_max.z().abs() < epsilon {
            normal = Vec3::new(0.0, 0.0, 1.0);
        }
        rec.t = t;
        rec.p = p;
        rec.set_face_normal(r, normal);
        rec.mat = Some(self.mat.clone());

        true
    }
}
