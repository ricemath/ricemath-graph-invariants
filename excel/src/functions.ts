import type { Graph } from "../../wasm/js/graph-invariants.js";
import { call, coefficients, engine } from "./engine.ts";

/**
 * Exact characteristic polynomial of the adjacency matrix.
 * @customfunction CHARACTERISTIC_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless integer coefficients from x^0 upward, as a column; large integers are digit text.
 */
export function characteristic_polynomial(g: Graph): (number | string)[][] {
  return call(() => coefficients(engine().f64.characteristic_polynomial(g)));
}

/**
 * Exact characteristic polynomial of the Laplacian matrix D - A.
 * @customfunction LAPLACIAN_CHARACTERISTIC_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless integer coefficients from x^0 upward, as a column; large integers are digit text.
 */
export function laplacian_characteristic_polynomial(g: Graph): (number | string)[][] {
  return call(() => coefficients(engine().f64.laplacian_characteristic_polynomial(g)));
}

/**
 * Exact characteristic polynomial of the signless Laplacian matrix D + A.
 * @customfunction SIGNLESS_LAPLACIAN_CHARACTERISTIC_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices.
 * @returns Dimensionless integer coefficients from x^0 upward, as a column; large integers are digit text.
 */
export function signless_laplacian_characteristic_polynomial(g: Graph): (number | string)[][] {
  return call(() => coefficients(engine().f64.signless_laplacian_characteristic_polynomial(g)));
}

/**
 * Exact characteristic polynomial of the shortest-path distance matrix.
 * @customfunction DISTANCE_CHARACTERISTIC_POLYNOMIAL
 * @param g Dimensionless simple undirected graph, 0 to 32 vertices, connected.
 * @returns Dimensionless integer coefficients from x^0 upward, as a column; large integers are digit text.
 */
export function distance_characteristic_polynomial(g: Graph): (number | string)[][] {
  return call(() => coefficients(engine().f64.distance_characteristic_polynomial(g)));
}
