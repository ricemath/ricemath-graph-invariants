import { load } from "../../wasm/js/graph-invariants.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, implementation: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

export const registrations = {
  CHARACTERISTIC_POLYNOMIAL: functions.characteristic_polynomial,
  LAPLACIAN_CHARACTERISTIC_POLYNOMIAL: functions.laplacian_characteristic_polynomial,
  SIGNLESS_LAPLACIAN_CHARACTERISTIC_POLYNOMIAL:
    functions.signless_laplacian_characteristic_polynomial,
  DISTANCE_CHARACTERISTIC_POLYNOMIAL: functions.distance_characteristic_polynomial,
  SEIDEL_CHARACTERISTIC_POLYNOMIAL: functions.seidel_characteristic_polynomial,
  WALK_COUNT: functions.walk_count,
  CLOSED_WALK_COUNT: functions.closed_walk_count,
  CHROMATIC_POLYNOMIAL: functions.chromatic_polynomial,
  CHROMATIC_NUMBER: functions.chromatic_number,
  LINE_GRAPH: functions.line_graph,
  CHROMATIC_INDEX: functions.chromatic_index,
  ACYCLIC_ORIENTATION_COUNT: functions.acyclic_orientation_count,
  PROPER_COLOURING_COUNT: functions.proper_colouring_count,
  LABELED_GRAPH_COUNT: functions.labeled_graph_count,
  CONNECTED_LABELED_GRAPH_COUNT: functions.connected_labeled_graph_count,
  LABELED_TREE_COUNT: functions.labeled_tree_count,
  UNLABELED_GRAPH_COUNT: functions.unlabeled_graph_count,
  UNLABELED_TREE_COUNT: functions.unlabeled_tree_count,
  LABELED_ROOTED_TREE_COUNT: functions.labeled_rooted_tree_count,
  LABELED_FOREST_COUNT: functions.labeled_forest_count,
  UNLABELED_ROOTED_TREE_COUNT: functions.unlabeled_rooted_tree_count,
  UNLABELED_CONNECTED_GRAPH_COUNT: functions.unlabeled_connected_graph_count,
  UNLABELED_FOREST_COUNT: functions.unlabeled_forest_count,
  LABELED_EVEN_GRAPH_COUNT: functions.labeled_even_graph_count,
  LABELED_BICOLOURED_GRAPH_COUNT: functions.labeled_bicoloured_graph_count,
  INDEPENDENCE_POLYNOMIAL: functions.independence_polynomial,
  CLIQUE_POLYNOMIAL: functions.clique_polynomial,
  INDEPENDENCE_NUMBER: functions.independence_number,
  CLIQUE_NUMBER: functions.clique_number,
  DOMINATION_POLYNOMIAL: functions.domination_polynomial,
  DOMINATION_NUMBER: functions.domination_number,
  INDEPENDENT_DOMINATION_NUMBER: functions.independent_domination_number,
  VERTEX_COVER_NUMBER: functions.vertex_cover_number,
  MATCHING_POLYNOMIAL: functions.matching_polynomial,
  PERFECT_MATCHING_COUNT: functions.perfect_matching_count,
  MATCHING_NUMBER: functions.matching_number,
  MAXIMUM_MATCHING: functions.maximum_matching,
  HOSOYA_INDEX: functions.hosoya_index,
  EDGE_COVER_NUMBER: functions.edge_cover_number,
  COMPONENT_COUNT: functions.component_count,
  DIAMETER: functions.diameter,
  RADIUS: functions.radius,
  WIENER_INDEX: functions.wiener_index,
  GIRTH: functions.girth,
  TRIANGLE_COUNT: functions.triangle_count,
  ECCENTRICITY: functions.eccentricity,
  CENTER: functions.center,
  PERIPHERY: functions.periphery,
  IS_BIPARTITE: functions.is_bipartite,
  ODD_GIRTH: functions.odd_girth,
  HYPER_WIENER_INDEX: functions.hyper_wiener_index,
  DEGREE_DISTANCE: functions.degree_distance,
  GUTMAN_INDEX: functions.gutman_index,
  ADJACENCY_SPECTRUM: functions.adjacency_spectrum,
  LAPLACIAN_SPECTRUM: functions.laplacian_spectrum,
  SIGNLESS_LAPLACIAN_SPECTRUM: functions.signless_laplacian_spectrum,
  NORMALIZED_LAPLACIAN_SPECTRUM: functions.normalized_laplacian_spectrum,
  SPANNING_TREE_COUNT: functions.spanning_tree_count,
  TUTTE_POLYNOMIAL: functions.tutte_polynomial,
  FLOW_POLYNOMIAL: functions.flow_polynomial,
  RELIABILITY_POLYNOMIAL: functions.reliability_polynomial,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_graph_invariants_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, implementation] of Object.entries(registrations)) {
    CustomFunctions.associate(id, implementation);
  }
});
