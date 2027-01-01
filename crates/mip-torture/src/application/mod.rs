//! Applications: families of models that people solve, one file each, for the family suite (`suite.rs`).
//!
//! How a model is written decides how hard it is as much as its numbers do, so a family draws both. What
//! it draws by `Draw::choose` and `Draw::number` has a name: a suite file narrows those choices, and a
//! report splits a reading by them. Every model has a feasible point, which a simple rule of its trade
//! finds. The optimum isn't known. They grow hard with the size, and no gate draws them unasked.
//!
//! To add a family write its file, name it in `APPLICATIONS` and give it a size in
//! `batteries/families.toml`. Use `STRESS` and `batteries/stress.toml` instead for opt-in probes.
//!
//! `LP_APPLICATIONS` has the families without an integer column. Theirs may be infeasible or unbounded, and
//! may come with a proof of the optimum.

use crate::case::{Case, Certificates};
use crate::family::{fin, instance, row, Draw, Family};
use mt_kernel::model::{Col, Row, Sense};
use mt_kernel::num::{q, ratio, Ext, Q};
use num_traits::Zero;
use std::ops::Range;

mod absolute_regression;
mod adams_johnson;
mod air_traffic_flow;
mod airline_recovery;
mod arc_routing;
mod assembly_line;
mod assignment;
mod assortment_pricing;
mod auction_design;
mod audit_staffing;
mod batch_process;
mod berth_allocation;
mod bike_rebalancing;
mod bin_packing;
mod birkhoff_decomposition;
mod blending;
mod board;
mod breeding_crosses;
mod budgeted_matching;
mod capital_selection;
mod car_sequencing;
mod cash_machines;
mod causal_network;
mod chance_constraints;
mod chip_tasks;
mod closest_string;
mod clustering_bounds;
mod code_decoding;
mod code_size_bounds;
mod colouring;
mod container_stowage;
mod continuous_multicommodity;
mod control_horizon;
mod correlated_equilibrium;
mod cost_sharing;
mod course_timetable;
mod covering;
mod covering_design;
mod crew_pairing;
mod crew_pairing_relaxation;
mod cut_distances;
mod cutting_stock;
mod cyclic_schedule;
mod diet_and_blends;
mod distribution_grid;
mod districts;
mod dominating_set;
mod dynamic_traffic;
mod economy_planning;
mod efficiency_analysis;
mod energy_system_expansion;
mod error_correcting_code;
mod evolution_trees;
mod exact_cover;
mod exposure_ranking;
mod facility_location;
mod farm_and_forest;
mod filter_design;
mod fixed_charge_network;
mod fleet_assignment;
mod floor_plan;
mod flux_balance;
mod freight_blocking;
mod gas_network;
mod gate_assignment;
mod gene_networks;
mod generator_maintenance;
mod graph;
mod graph_genus;
mod grid_expansion;
mod groundwater_wells;
mod group_tests;
mod guards_attackers;
mod heat_sources;
mod hub_location;
mod image_restoration;
mod information_inequalities;
mod interdiction;
mod job_shop;
mod kidney_exchange;
mod labelling_relaxation;
mod land_parcels;
mod latin_square;
mod limit_load;
mod local_energy;
mod local_models;
mod location_privacy;
mod logic_design;
mod lossy_network;
mod lot_sizing;
mod manpower_and_training;
mod map;
mod margin_classifiers;
mod market_split;
mod matched_pairs;
mod matched_studies;
mod matrix_products;
mod median_sites;
mod minimum_cost_flow;
mod multi_period_dispatch;
mod multicommodity;
mod nesting;
mod network_bounds;
mod network_capacity_plan;
mod network_power_flow;
mod network_tolls;
mod offer_sets;
mod open_pit;
mod operating_rooms;
mod optical_spectrum;
mod optimal_transport;
mod option_price_bounds;
mod packing;
mod parallel_machines;
mod partitioning;
mod periodic_timetable;
mod personnel_tasks;
mod pickup_delivery;
mod pipe_routes;
mod pipeline_batches;
mod point_triangulations;
mod polynomial_bounds;
mod power_market;
mod preference_matching;
mod prepacks;
mod prize_tours;
mod process_synthesis;
mod product_configuration;
mod production_inventory;
mod project_crashing;
mod project_scheduling;
mod protein_energies;
mod published_tables;
mod pure_pixels;
mod quadratic_assignment;
mod quay_cranes;
mod queue_bounds;
mod radiation_apertures;
mod radiotherapy_dose;
mod registers_and_memory;
mod reservoirs_on_a_tree;
mod road_repair;
mod road_upkeep;
mod robot_paths;
mod robust_production_inventory;
mod robust_selection;
mod rock_minerals;
mod rolling_stock;
mod satellite_schedule;
mod scale_investment;
mod scan_surfaces;
mod scenarios;
mod seat_control;
mod sensor_placement;
mod sequence_gaps;
mod sequences;
mod shared_containers;
mod shipping_cargo;
mod shortest_cycles;
mod smooth_predictions;
mod sparse_recovery;
mod sparse_regression;
mod stability_proofs;
mod stable_set;
mod steel_casting;
mod steiner_tree;
mod step_planning;
mod storage_dispatch;
mod supply_under_scenarios;
mod switched_control;
mod table_protection;
mod teams_and_chances;
mod technician_teams;
mod time_indexed;
mod tour_bounds;
mod traffic_signals;
mod transmission_switching;
mod travelling_salesman;
mod tree_network;
mod truss;
mod two_stage_recourse;
mod unit_commitment;
mod vehicle_routing;
mod wireless_network;
mod xray_images;
mod zero_sum_game;

/// Only by explicit name: `checked` draws the whole `applications` group.
pub const STRESS: [(&str, Family); 3] = [
    ("capital-selection", capital_selection::capital_selection),
    ("crew-pairing", crew_pairing::crew_pairing),
    ("grid-expansion", grid_expansion::grid_expansion),
];

pub const APPLICATIONS: [(&str, Family); 113] = [
    ("air-traffic-flow", air_traffic_flow::air_traffic_flow),
    ("airline-recovery", airline_recovery::airline_recovery),
    ("arc-routing", arc_routing::arc_routing),
    ("assembly-line", assembly_line::assembly_line),
    ("assignment", assignment::assignment),
    ("assortment-pricing", assortment_pricing::assortment_pricing),
    ("batch-process", batch_process::batch_process),
    ("berth-allocation", berth_allocation::berth_allocation),
    ("bike-rebalancing", bike_rebalancing::bike_rebalancing),
    ("bin-packing", bin_packing::bin_packing),
    ("birkhoff-decomposition", birkhoff_decomposition::birkhoff_decomposition),
    ("blending", blending::blending),
    ("board", board::board),
    ("breeding-crosses", breeding_crosses::breeding_crosses),
    ("car-sequencing", car_sequencing::car_sequencing),
    ("cash-machines", cash_machines::cash_machines),
    ("causal-network", causal_network::causal_network),
    ("chance-constraints", chance_constraints::chance_constraints),
    ("chip-tasks", chip_tasks::chip_tasks),
    ("closest-string", closest_string::closest_string),
    ("colouring", colouring::colouring),
    ("container-stowage", container_stowage::container_stowage),
    ("course-timetable", course_timetable::course_timetable),
    ("covering", covering::covering),
    ("covering-design", covering_design::covering_design),
    ("cutting-stock", cutting_stock::cutting_stock),
    ("cyclic-schedule", cyclic_schedule::cyclic_schedule),
    ("distribution-grid", distribution_grid::distribution_grid),
    ("districts", districts::districts),
    ("dominating-set", dominating_set::dominating_set),
    ("error-correcting-code", error_correcting_code::error_correcting_code),
    ("evolution-trees", evolution_trees::evolution_trees),
    ("exact-cover", exact_cover::exact_cover),
    ("facility-location", facility_location::facility_location),
    ("fixed-charge-network", fixed_charge_network::fixed_charge_network),
    ("fleet-assignment", fleet_assignment::fleet_assignment),
    ("floor-plan", floor_plan::floor_plan),
    ("freight-blocking", freight_blocking::freight_blocking),
    ("gate-assignment", gate_assignment::gate_assignment),
    ("gene-networks", gene_networks::gene_networks),
    ("generator-maintenance", generator_maintenance::generator_maintenance),
    ("graph-genus", graph_genus::graph_genus),
    ("group-tests", group_tests::group_tests),
    ("guards-attackers", guards_attackers::guards_attackers),
    ("hub-location", hub_location::hub_location),
    ("interdiction", interdiction::interdiction),
    ("job-shop", job_shop::job_shop),
    ("kidney-exchange", kidney_exchange::kidney_exchange),
    ("land-parcels", land_parcels::land_parcels),
    ("latin-square", latin_square::latin_square),
    ("local-energy", local_energy::local_energy),
    ("logic-design", logic_design::logic_design),
    ("lot-sizing", lot_sizing::lot_sizing),
    ("market-split", market_split::market_split),
    ("matched-pairs", matched_pairs::matched_pairs),
    ("matrix-products", matrix_products::matrix_products),
    ("median-sites", median_sites::median_sites),
    ("multicommodity", multicommodity::multicommodity),
    ("nesting", nesting::nesting),
    ("network-tolls", network_tolls::network_tolls),
    ("open-pit", open_pit::open_pit),
    ("operating-rooms", operating_rooms::operating_rooms),
    ("optical-spectrum", optical_spectrum::optical_spectrum),
    ("packing", packing::packing),
    ("parallel-machines", parallel_machines::parallel_machines),
    ("partitioning", partitioning::partitioning),
    ("periodic-timetable", periodic_timetable::periodic_timetable),
    ("personnel-tasks", personnel_tasks::personnel_tasks),
    ("pickup-delivery", pickup_delivery::pickup_delivery),
    ("pipe-routes", pipe_routes::pipe_routes),
    ("pipeline-batches", pipeline_batches::pipeline_batches),
    ("power-market", power_market::power_market),
    ("preference-matching", preference_matching::preference_matching),
    ("prepacks", prepacks::prepacks),
    ("prize-tours", prize_tours::prize_tours),
    ("process-synthesis", process_synthesis::process_synthesis),
    ("product-configuration", product_configuration::product_configuration),
    ("project-scheduling", project_scheduling::project_scheduling),
    ("quadratic-assignment", quadratic_assignment::quadratic_assignment),
    ("quay-cranes", quay_cranes::quay_cranes),
    ("radiation-apertures", radiation_apertures::radiation_apertures),
    ("registers-and-memory", registers_and_memory::registers_and_memory),
    ("road-repair", road_repair::road_repair),
    ("road-upkeep", road_upkeep::road_upkeep),
    ("robot-paths", robot_paths::robot_paths),
    ("robust-selection", robust_selection::robust_selection),
    ("rolling-stock", rolling_stock::rolling_stock),
    ("satellite-schedule", satellite_schedule::satellite_schedule),
    ("scale-investment", scale_investment::scale_investment),
    ("scenarios", scenarios::scenarios),
    ("sensor-placement", sensor_placement::sensor_placement),
    ("sequence-gaps", sequence_gaps::sequence_gaps),
    ("sequences", sequences::sequences),
    ("shared-containers", shared_containers::shared_containers),
    ("sparse-regression", sparse_regression::sparse_regression),
    ("stable-set", stable_set::stable_set),
    ("steel-casting", steel_casting::steel_casting),
    ("steiner-tree", steiner_tree::steiner_tree),
    ("step-planning", step_planning::step_planning),
    ("storage-dispatch", storage_dispatch::storage_dispatch),
    ("switched-control", switched_control::switched_control),
    ("table-protection", table_protection::table_protection),
    ("teams-and-chances", teams_and_chances::teams_and_chances),
    ("technician-teams", technician_teams::technician_teams),
    ("time-indexed", time_indexed::time_indexed),
    ("traffic-signals", traffic_signals::traffic_signals),
    ("transmission-switching", transmission_switching::transmission_switching),
    ("travelling-salesman", travelling_salesman::travelling_salesman),
    ("tree-network", tree_network::tree_network),
    ("truss", truss::truss),
    ("unit-commitment", unit_commitment::unit_commitment),
    ("vehicle-routing", vehicle_routing::vehicle_routing),
    ("wireless-network", wireless_network::wireless_network),
];

/// Apart from the others, because a battery that names `applications` takes models with integers.
pub const LP_APPLICATIONS: [(&str, Family); 68] = [
    ("absolute-regression", absolute_regression::absolute_regression),
    ("adams-johnson", adams_johnson::adams_johnson),
    ("auction-design", auction_design::auction_design),
    ("audit-staffing", audit_staffing::audit_staffing),
    ("budgeted-matching", budgeted_matching::budgeted_matching),
    ("clustering-bounds", clustering_bounds::clustering_bounds),
    ("code-decoding", code_decoding::code_decoding),
    ("code-size-bounds", code_size_bounds::code_size_bounds),
    ("continuous-multicommodity", continuous_multicommodity::continuous_multicommodity),
    ("control-horizon", control_horizon::control_horizon),
    ("correlated-equilibrium", correlated_equilibrium::correlated_equilibrium),
    ("cost-sharing", cost_sharing::cost_sharing),
    ("crew-pairing-relaxation", crew_pairing_relaxation::crew_pairing_relaxation),
    ("cut-distances", cut_distances::cut_distances),
    ("diet-and-blends", diet_and_blends::diet_and_blends),
    ("dynamic-traffic", dynamic_traffic::dynamic_traffic),
    ("economy-planning", economy_planning::economy_planning),
    ("efficiency-analysis", efficiency_analysis::efficiency_analysis),
    ("energy-system-expansion", energy_system_expansion::energy_system_expansion),
    ("exposure-ranking", exposure_ranking::exposure_ranking),
    ("farm-and-forest", farm_and_forest::farm_and_forest),
    ("filter-design", filter_design::filter_design),
    ("flux-balance", flux_balance::flux_balance),
    ("gas-network", gas_network::gas_network),
    ("groundwater-wells", groundwater_wells::groundwater_wells),
    ("heat-sources", heat_sources::heat_sources),
    ("image-restoration", image_restoration::image_restoration),
    ("information-inequalities", information_inequalities::information_inequalities),
    ("labelling-relaxation", labelling_relaxation::labelling_relaxation),
    ("limit-load", limit_load::limit_load),
    ("local-models", local_models::local_models),
    ("location-privacy", location_privacy::location_privacy),
    ("lossy-network", lossy_network::lossy_network),
    ("manpower-and-training", manpower_and_training::manpower_and_training),
    ("margin-classifiers", margin_classifiers::margin_classifiers),
    ("matched-studies", matched_studies::matched_studies),
    ("minimum-cost-flow", minimum_cost_flow::minimum_cost_flow),
    ("multi-period-dispatch", multi_period_dispatch::multi_period_dispatch),
    ("network-bounds", network_bounds::network_bounds),
    ("network-capacity-plan", network_capacity_plan::network_capacity_plan),
    ("network-power-flow", network_power_flow::network_power_flow),
    ("offer-sets", offer_sets::offer_sets),
    ("optimal-transport", optimal_transport::optimal_transport),
    ("option-price-bounds", option_price_bounds::option_price_bounds),
    ("point-triangulations", point_triangulations::point_triangulations),
    ("polynomial-bounds", polynomial_bounds::polynomial_bounds),
    ("production-inventory", production_inventory::production_inventory),
    ("project-crashing", project_crashing::project_crashing),
    ("protein-energies", protein_energies::protein_energies),
    ("published-tables", published_tables::published_tables),
    ("pure-pixels", pure_pixels::pure_pixels),
    ("queue-bounds", queue_bounds::queue_bounds),
    ("radiotherapy-dose", radiotherapy_dose::radiotherapy_dose),
    ("reservoirs-on-a-tree", reservoirs_on_a_tree::reservoirs_on_a_tree),
    ("robust-production-inventory", robust_production_inventory::robust_production_inventory),
    ("rock-minerals", rock_minerals::rock_minerals),
    ("scan-surfaces", scan_surfaces::scan_surfaces),
    ("seat-control", seat_control::seat_control),
    ("shipping-cargo", shipping_cargo::shipping_cargo),
    ("shortest-cycles", shortest_cycles::shortest_cycles),
    ("smooth-predictions", smooth_predictions::smooth_predictions),
    ("sparse-recovery", sparse_recovery::sparse_recovery),
    ("stability-proofs", stability_proofs::stability_proofs),
    ("supply-under-scenarios", supply_under_scenarios::supply_under_scenarios),
    ("tour-bounds", tour_bounds::tour_bounds),
    ("two-stage-recourse", two_stage_recourse::two_stage_recourse),
    ("xray-images", xray_images::xray_images),
    ("zero-sum-game", zero_sum_game::zero_sum_game),
];

/// What `Plan::answered` can prove of a linear program.
const ANSWERS: [&str; 3] = ["drawn", "planted", "infeasible"];

/// A sum of columns, each with its coefficient.
type Terms = Vec<(usize, Q)>;

/// A model under construction: its columns, its rows, and the value of each column in a feasible point.
#[derive(Default)]
pub struct Plan {
    pub cols: Vec<Col>,
    rows: Vec<Row>,
    pub x: Vec<Q>,
}

impl Plan {
    /// A column from zero to `upper`, and its value in the point.
    pub fn col(&mut self, integer: bool, upper: Ext, cost: Q, value: Q) -> usize {
        self.cols.push(Col { name: format!("x{}", self.cols.len()), lower: fin(q(0)), upper, integer, cost });
        self.x.push(value);
        self.cols.len() - 1
    }

    pub fn binary(&mut self, cost: i64, value: bool) -> usize {
        self.col(true, fin(q(1)), q(cost), q(i64::from(value)))
    }

    /// A column that is named more than once gets the sum of its coefficients.
    pub fn row(&mut self, lower: Ext, upper: Ext, mut coefs: Vec<(usize, Q)>) {
        coefs.sort_by_key(|(col, _)| *col);
        coefs.dedup_by(|next, kept| {
            let same = next.0 == kept.0;
            if same {
                kept.1 += &next.1;
            }
            same
        });
        coefs.retain(|(_, coef)| !coef.is_zero());
        self.rows.push(row(self.rows.len(), lower, upper, coefs));
    }

    pub fn at_most(&mut self, side: i64, coefs: Vec<(usize, Q)>) {
        self.row(Ext::NegInf, fin(q(side)), coefs);
    }

    pub fn at_least(&mut self, side: i64, coefs: Vec<(usize, Q)>) {
        self.row(fin(q(side)), Ext::PosInf, coefs);
    }

    pub fn equal(&mut self, side: i64, coefs: Vec<(usize, Q)>) {
        self.row(fin(q(side)), fin(q(side)), coefs);
    }

    /// Adds a sum of columns to the objective, `times` over.
    pub fn charge(&mut self, times: Q, coefs: &[(usize, Q)]) {
        coefs.iter().for_each(|(col, coef)| self.cols[*col].cost += coef * &times);
    }

    /// Rows for `count` pairs of items that share a place, or that never do: drawn pairs that the point has so.
    /// `cols` has the column that puts an item into a place, place by place, if it may go there.
    pub fn pairs(&mut self, draw: &Draw, count: usize, together: bool, cols: &[Vec<Option<usize>>]) {
        // Where an item is. One that is counted together with others takes part in no pair.
        let sits = |item: usize| {
            let own: Vec<usize> = cols.iter().filter_map(|cols| cols[item]).collect();
            let alone = own.iter().all(|col| self.cols[*col].upper == fin(q(1)))
                && own.iter().map(|col| &self.x[*col]).sum::<Q>() == q(1);
            cols.iter().position(|cols| alone && cols[item].is_some_and(|col| self.x[col] == q(1)))
        };
        let placed: Vec<(usize, usize)> = (0..cols[0].len()).filter_map(|item| Some((item, sits(item)?))).collect();
        let mut pairs = Vec::new();
        for (at, (one, place)) in placed.iter().enumerate() {
            pairs.extend(
                placed[at + 1..].iter().filter(|(_, other)| (place == other) == together).map(|(other, _)| (*one, *other)),
            );
        }
        for _ in 0..count.min(pairs.len()) {
            let (one, other) = pairs.swap_remove(draw.int(0, pairs.len() as i64 - 1) as usize);
            for cols in cols {
                let pair: Vec<usize> = [cols[one], cols[other]].into_iter().flatten().collect();
                match pair[..] {
                    [one, other] if together => self.equal(0, vec![(one, q(1)), (other, q(-1))]),
                    [alone] if together => self.equal(0, vec![(alone, q(1))]),
                    [one, other] => self.at_most(1, vec![(one, q(1)), (other, q(1))]),
                    _ => {}
                }
            }
        }
    }

    pub fn case(self, family: &str) -> Result<Case, String> {
        let point = Some(self.x.clone());
        self.certified(family, Certificates { point, ..Certificates::default() })
    }

    /// A linear program with one of `ANSWERS`. `drawn` keeps the costs of the trade, and only the point is known.
    /// `planted` replaces them by costs under which the point is optimal: a multiplier for each row that is tight
    /// there and a reduced cost for each column at a bound, which prove it. `infeasible` adds a budget below that
    /// optimum, so that the same multipliers prove that there is no point.
    pub fn answered(mut self, draw: &Draw, family: &str, answer: &str) -> Result<Case, String> {
        if answer == "drawn" {
            return self.case(family);
        }
        let weight = |low: bool, high: bool| q(draw.int(if high { -9 } else { 0 }, if low { 9 } else { 0 }));
        let mut costs: Vec<Q> = Vec::new();
        for (col, value) in self.cols.iter().zip(&self.x) {
            costs.push(weight(col.lower == fin(value.clone()), col.upper == fin(value.clone())));
        }
        let mut dual = Vec::new();
        for row in &self.rows {
            let value = fin(row.coefs.iter().map(|(col, coef)| coef * &self.x[*col]).sum());
            let weight = weight(row.lower == value, row.upper == value);
            row.coefs.iter().for_each(|(col, coef)| costs[*col] += coef * &weight);
            dual.push(weight);
        }
        self.cols.iter_mut().zip(costs).for_each(|(col, cost)| col.cost = cost);
        let mut certificates = Certificates::default();
        if answer == "infeasible" {
            let least: Q = self.cols.iter().zip(&self.x).map(|(col, value)| &col.cost * value).sum();
            // Far enough below that no sum of tolerances reaches it.
            let far = (&least).max(&-&least) * ratio(draw.pick(&[1, 10, 100]), 1000);
            let costs = self.cols.iter().enumerate().map(|(index, col)| (index, col.cost.clone())).collect();
            self.row(Ext::NegInf, fin((least - far).floor() - q(1)), costs);
            dual.push(q(-1));
            certificates.farkas = Some(dual);
        } else {
            (certificates.point, certificates.dual) = (Some(self.x.clone()), Some(dual));
        }
        let case = self.certified(family, certificates)?;
        let proven = answer == "infeasible" || case.facts.lower == case.facts.upper;
        proven.then_some(case).ok_or_else(|| format!("the multipliers don't prove the point of {family} optimal"))
    }

    /// The model with what its family proves about it, which need not be a point.
    pub fn certified(self, family: &str, certificates: Certificates) -> Result<Case, String> {
        Case::certify(family, instance(Sense::Min, q(0), self.cols, self.rows), certificates)
    }
}

/// The round number that people take for a large one when they don't work out how large it has to be.
pub fn careless(most: i64) -> i64 {
    10_i64.pow((5 * most.max(1)).ilog10() + 1)
}

/// A task on a grid of periods, with a binary for each. It is set where the task starts (a pulse), from there
/// on (a step), or wherever the task is worked on.
pub struct Timed {
    first: i64,
    cols: Vec<usize>,
    step: bool,
}

impl Timed {
    /// Binaries for the periods `first` to `last`, which are set in the point during `set`.
    pub fn new(plan: &mut Plan, step: bool, first: i64, last: i64, set: Range<i64>) -> Timed {
        let cols: Vec<usize> = (first..=last).map(|period| plan.binary(0, set.contains(&period))).collect();
        for pair in cols.windows(2).filter(|_| step) {
            plan.at_most(0, vec![(pair[0], q(1)), (pair[1], q(-1))]);
        }
        Timed { first, cols, step }
    }

    pub fn periods(&self) -> Range<i64> {
        self.first..self.first + self.cols.len() as i64
    }

    /// How often the task starts, or is worked on, in the periods `from` to `to`.
    pub fn within(&self, from: i64, to: i64) -> Vec<(usize, Q)> {
        let (from, to) = ((from - self.first).max(0), (to - self.first).min(self.cols.len() as i64 - 1));
        if to < from {
            return Vec::new();
        }
        let (from, to) = (from as usize, to as usize);
        if self.step {
            let before = (from > 0).then(|| (self.cols[from - 1], q(-1)));
            return before.into_iter().chain([(self.cols[to], q(1))]).collect();
        }
        self.cols[from..=to].iter().map(|col| (*col, q(1))).collect()
    }

    /// `weight` of the periods where the task starts or is worked on.
    pub fn weighed(&self, weight: impl Fn(i64) -> i64) -> Vec<(usize, Q)> {
        let part = |period| self.within(period, period).into_iter().map(move |(col, coef)| (col, coef, period));
        self.periods().flat_map(part).map(|(col, coef, period)| (col, coef * q(weight(period)))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::family::{Choices, Draw, Word};
    use crate::neighbour::spread;
    use crate::transform::{Mapped, TRANSFORMS};
    use mt_kernel::audit::{audit, Tier};
    use mt_kernel::mps;

    /// Every choice narrowed to the value it had.
    fn as_made(choices: &[(&'static str, String)]) -> Choices {
        let word =
            |value: &String| value.parse().map_or_else(|_| vec![Word::Text(value.clone())], |value| vec![Word::Number(value); 2]);
        choices.iter().map(|(name, value)| (name.to_string(), word(value))).collect()
    }

    #[test]
    fn stress_models_scale_the_dispatch_duties_and_budgets_independently() {
        let model = |family: Family, choices: &[(&'static str, i64)]| {
            let only = choices.iter().map(|(name, n)| (name.to_string(), vec![Word::Number(*n); 2])).collect();
            family(&Draw::alone(1, 17, &only)).unwrap().instance
        };
        // A second weather scenario doubles the dispatch, not the investments.
        let grid = model(grid_expansion::grid_expansion, &[("zones", 3), ("hours", 5), ("weather", 2)]);
        assert_eq!(grid.cols.iter().filter(|c| c.integer).count(), 6);
        assert_eq!(grid.rows.iter().filter(|r| r.lower == r.upper).count(), 30);

        // Each leg admits one short duty and a choice of two bases and three spokes for the rest.
        let crew = model(crew_pairing::crew_pairing, &[("bases", 2), ("spokes", 3)]);
        let legs: Vec<_> = crew.rows.iter().filter(|r| r.lower == r.upper).collect();
        assert_eq!(legs.len(), 24);
        assert!(legs.iter().all(|r| r.upper == fin(q(1)) && r.coefs.len() == 7));

        // With a unit premium, project value exceeds total spending by exactly one.
        let capital = model(capital_selection::capital_selection, &[("projects", 11), ("budgets", 3), ("premium", 1)]);
        let budgets: Vec<_> = capital.rows.iter().filter(|r| r.coefs.len() == 11).collect();
        assert_eq!(budgets.len(), 3);
        for (j, col) in capital.cols.iter().enumerate() {
            assert_eq!(-&col.cost, q(1) + budgets.iter().map(|r| &r.coefs[j].1).sum::<Q>());
        }
    }

    #[test]
    fn every_application_has_a_point_and_a_name_for_each_choice() {
        let named = |name: &str| crate::family::every().iter().filter(|(other, _)| *other == name).count();
        for (name, family) in APPLICATIONS.into_iter().chain(STRESS).chain(LP_APPLICATIONS) {
            assert_eq!(named(name), 1, "two families are called {name}");
            let whole = !LP_APPLICATIONS.iter().any(|(known, _)| *known == name);
            for index in 0..24 {
                let (size, seed, all) = (1 + index as i64 % 2, spread(7, index), Choices::new());
                let draw = Draw::alone(size, seed, &all);
                let case = family(&draw).unwrap_or_else(|error| panic!("{name} {index}: {error}"));
                assert_eq!(case.family, name);
                assert_eq!(case.instance.cols.iter().any(|col| col.integer), whole, "{name} {index}");
                assert!(case.facts.upper.finite().is_some() || !whole, "{name} {index}");
                assert_eq!(mps::parse(&mps::write(&case.instance).unwrap()).unwrap(), case.instance, "{name} {index}");
                // A name that stands for two draws, or a draw that a narrowed choice moves, would give another model.
                let choices = draw.choices().unwrap();
                assert!(choices.len() >= 4, "{name} names {choices:?}");
                let only = as_made(&choices);
                let again = Draw::alone(size, seed, &only);
                assert_eq!(family(&again).unwrap().instance, case.instance, "{name} {index}: {choices:?}");
                assert_eq!(again.choices().unwrap(), choices);
            }
        }
    }

    /// Short activities in a row and half as much time again ask for crews after the last period that has any.
    #[test]
    fn a_project_has_crews_in_every_period_that_it_may_take() {
        let all = Choices::new();
        for index in [320, 2732] {
            project_scheduling::project_scheduling(&Draw::alone(1, spread(99, index), &all)).unwrap();
        }
    }

    /// The eight points of these two draws have no four that are all near each other, so they give no solid.
    #[test]
    fn a_shape_has_solids_also_where_the_points_give_none() {
        let all = Choices::new();
        for (size, index) in [(2, 952), (1, 1914)] {
            let draw = Draw::alone(size, spread(4242, index), &all);
            shortest_cycles::shortest_cycles(&draw).unwrap();
            assert!(draw.choices().unwrap().contains(&("shape", "points".to_string())), "{index}");
        }
    }

    #[test]
    fn a_suite_narrows_a_choice_and_hears_of_one_that_there_is_not() {
        let narrowed = |only: Choices| {
            let draw = Draw::alone(3, 5, &only);
            facility_location::facility_location(&draw).unwrap();
            draw.choices()
        };
        let only = |name: &str, words: &[Word]| Choices::from([(name.to_string(), words.to_vec())]);
        let made = narrowed(only("customers", &[Word::Number(7), Word::Number(9)])).unwrap();
        let customers: i64 = made.iter().find(|(name, _)| *name == "customers").unwrap().1.parse().unwrap();
        assert!((7..=9).contains(&customers));
        let made = narrowed(only("room", &[Word::Number(120)])).unwrap();
        assert!(made.contains(&("room", "120".to_string())));
        assert!(narrowed(only("rooms", &[Word::Number(120)])).unwrap_err().contains("no choice \"rooms\""));
        assert!(narrowed(only("room", &[Word::Number(121)])).unwrap_err().contains("none of these values"));
    }

    #[test]
    fn a_dispatch_model_proves_what_its_answer_says_and_so_does_every_rewrite_of_it() {
        for answer in ["planted", "drawn", "infeasible", "unbounded"] {
            let only = Choices::from([("answer".to_string(), vec![Word::Text(answer.to_string())])]);
            for index in 0..100 {
                let draw = Draw::alone(1 + index as i64 % 4, spread(11, index), &only);
                let case = multi_period_dispatch::multi_period_dispatch(&draw).unwrap();
                let (lower, upper) = (&case.facts.lower, &case.facts.upper);
                let proven = match answer {
                    "planted" => lower == upper && upper.finite().is_some(),
                    "drawn" => upper.finite().is_some(),
                    "infeasible" => *lower == Ext::PosInf,
                    _ => *upper == Ext::NegInf,
                };
                assert!(proven, "{answer} {index}: {lower:?} to {upper:?}");
                let mut mapped = Mapped::identity(case.instance.clone());
                for (_, transform) in TRANSFORMS {
                    mapped = transform(mapped, &draw);
                }
                assert_eq!(mapped.push(&case.certificates).facts(&mapped.instance).unwrap(), case.facts, "{answer} {index}");
            }
        }
    }

    #[test]
    fn a_linear_program_proves_the_answer_that_was_asked_for() {
        for (name, family) in LP_APPLICATIONS.into_iter().filter(|(name, _)| *name != "multi-period-dispatch") {
            for (answer, index) in ANSWERS.iter().flat_map(|answer| (0..12).map(move |index| (answer, index))) {
                let only = Choices::from([("answer".to_string(), vec![Word::Text(answer.to_string())])]);
                let draw = Draw::alone(1 + index as i64 % 3, spread(13, index), &only);
                let case = family(&draw).unwrap();
                let (lower, upper) = (&case.facts.lower, &case.facts.upper);
                let proven = match *answer {
                    "drawn" => upper.finite().is_some(),
                    "planted" => lower == upper && upper.finite().is_some(),
                    _ => *lower == Ext::PosInf,
                };
                assert!(proven, "{name} {answer} {index}: {lower:?} to {upper:?}");
                let mut mapped = Mapped::identity(case.instance.clone());
                for (_, transform) in TRANSFORMS {
                    mapped = transform(mapped, &draw);
                }
                assert_eq!(
                    mapped.push(&case.certificates).facts(&mapped.instance).unwrap(),
                    case.facts,
                    "{name} {answer} {index}"
                );
            }
        }
    }

    /// A gain on repeated costs that is gone on the twin comes from folding the model.
    #[test]
    fn a_model_with_its_own_costs_has_a_twin_that_differs_in_nothing_else() {
        let families: [Family; 2] =
            [network_capacity_plan::network_capacity_plan, supply_under_scenarios::supply_under_scenarios];
        for (family, index) in families.into_iter().flat_map(|family| (0..12).map(move |index| (family, index))) {
            let [repeated, own] = ["repeated", "their own"].map(|costs| {
                let word = |text: &str| vec![Word::Text(text.to_string())];
                let only = Choices::from([("answer".to_string(), word("drawn")), ("costs".to_string(), word(costs))]);
                family(&Draw::alone(2, spread(21, index), &only)).unwrap().instance
            });
            let costs = |model: &mt_kernel::model::Instance| {
                let mut costs: Vec<Q> = model.cols.iter().map(|col| col.cost.clone()).collect();
                costs.sort();
                costs.dedup();
                costs.len()
            };
            assert!(costs(&repeated) <= 16 && costs(&own) >= 60, "{index}: {} and {}", costs(&repeated), costs(&own));
            let mut same = own.clone();
            same.cols.iter_mut().zip(&repeated.cols).for_each(|(col, other)| col.cost = other.cost.clone());
            assert_eq!(same, repeated, "{index}");
        }
    }

    /// Equal costs alone could leave one optimum.
    #[test]
    fn a_planted_dispatch_with_ties_has_a_second_optimum() {
        let word = |text: &str| vec![Word::Text(text.to_string())];
        let only = Choices::from([("answer".to_string(), word("planted")), ("ties".to_string(), vec![Word::Flag(true)])]);
        for index in 0..60 {
            let case = multi_period_dispatch::multi_period_dispatch(&Draw::alone(2, spread(5, index), &only)).unwrap();
            let point = case.certificates.point.unwrap();
            // The plant that sets the first price comes first, and one of the columns after it is its twin.
            let other = (1..point.len()).any(|twin| {
                let mut other = point.clone();
                other[0] += ratio(1, 2);
                other[twin] -= ratio(1, 2);
                let audit = audit(&case.instance, &other);
                audit.tier == Tier::Exact && fin(case.instance.min_form(&audit.objective)) == case.facts.lower
            });
            assert!(other, "{index}");
        }
    }
}
