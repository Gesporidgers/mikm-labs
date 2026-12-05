use std::f64::consts::PI;

use csv::WriterBuilder;
use serde::Serialize;

const MU: f64 = 4. * PI;
const DT: f64 = 0.0002;

struct Planet {
    name: &'static str,
    a: f64,
    e: f64,
    point: Point,
    vx: f64,
    vy: f64
}

#[derive(Clone, Copy, Debug, Serialize)]
struct Point(f64, f64);

fn accel(point: Point) -> Point {
    let dist = (point.0*point.0 + point.1*point.1).sqrt();
    let c = -MU / (dist * dist * dist);
    Point(c * point.0,c * point.1)
}

fn main() {
    let mut STEPS: usize = 2500;
    let mut planets: [Planet; 4] = [Planet{
        name: "Mercury",
        a: 0.387099,
        e: 0.205636,
        point: Point(0., 0.),
        vx: 0.,
        vy: 0.
    },
    Planet {
        name:"Venus",
        a: 0.723336,
        e: 0.006777,
        point: Point(0., 0.),
        vx: 0.,
        vy: 0.
    },
    Planet {
        name: "Earth",
        a: 1.000003,
        e: 0.016711,
        point: Point(0., 0.),
        vx: 0.,
        vy: 0.,
    },
    Planet {
        name: "Mars",
        a: 1.523710,
        e: 0.093394,
        point: Point(0., 0.),
        vx: 0.,
        vy: 0.
    }
    ];

    for mut planet  in planets {
        let r0 = planet.a  * (1. - planet.e);
        planet.point = Point(r0, 0.);
        planet.vx = 0.;
        planet.vy = (MU * (2. / r0 - 1. / planet.a)).sqrt();
        let mut a = accel(planet.point);

        let mut trajectory: Vec<Point> = Vec::with_capacity(STEPS);

        let mut wtr = WriterBuilder::new()
                    .has_headers(false)
                    .from_path(format!("points_{}.csv", planet.name)).unwrap();

        wtr.serialize(planet.point);
        wtr.flush();

        for i in 1..STEPS {
            let speed_half = (planet.vx + a.0 * DT / 2., planet.vy + a.1 * DT / 2.);

            planet.point = Point(planet.point.0 + speed_half.0 * DT, planet.point.1 + speed_half.1 * DT);
            a = accel(planet.point);
            
            let speed = (speed_half.0 + a.0 * DT / 2., speed_half.1 + a.1 * DT / 2.);

            planet.vx = speed.0;
            planet.vy = speed.1;

            wtr.serialize(planet.point);
            wtr.flush();
        }

        STEPS = STEPS * 2;

    }
}