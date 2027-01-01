# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### signless_laplacian_characteristic_polynomial

**In plain words:** Gives a list of whole numbers that acts as a fingerprint of a network, built from how many links meet at each point and which points touch. Use it to compare two networks, such as road maps or wiring plans, without drawing them.

### distance_characteristic_polynomial

**In plain words:** Gives a list of whole numbers that acts as a fingerprint of a network, built from the shortest trip length between every pair of points. Use it to compare two connected road or pipe layouts by how far apart their points are.

### seidel_characteristic_polynomial

**In plain words:** Gives a list of whole numbers that acts as a fingerprint of a network, built from a table that marks each pair of points as linked or not linked. Use it to check whether two friendship maps can be the same.

### walk_count

**In plain words:** Counts the routes of a chosen length that can start at any point and end at any point, when each step follows a link. Use it to see how many ways a message can travel through a network in that many hops.

### closed_walk_count

**In plain words:** Counts the routes of a chosen length that follow links and end where they began. Use it to see how many round trips of that many steps a delivery van can make on a road network.

### line_graph

**In plain words:** Builds a new network in which each link of the old one becomes a point, and two points touch when the old links shared an end. Use it to turn a question about roads into a question about the meetings of roads at junctions.

### chromatic_index

**In plain words:** Finds the fewest colours needed to paint every link of a network so that no two links that meet at a point share a colour. Use it to plan time slots for matches where each team plays once per slot.

### acyclic_orientation_count

**In plain words:** Counts the ways to give every link of a network a one-way direction so that you can never travel in a loop. Use it to count valid orders of tasks when each link says which task must come first.

### proper_colouring_count

**In plain words:** Counts the ways to paint every point of a network with a given set of colours so that linked points never share a colour. Use it to count valid radio channel plans for neighbouring towers.

### labeled_rooted_tree_count

**In plain words:** Counts the branching structures without loops that you can build on named points when one point is marked as the top. Use it to count possible reporting charts for a team whose members all have names and one boss.

### labeled_forest_count

**In plain words:** Counts the ways to link named points with no loops, where the result may fall into several separate pieces. Use it to count the possible sets of cable runs between named offices that never form a ring.

### unlabeled_rooted_tree_count

**In plain words:** Counts the distinct shapes of branching structures with a marked top point, when the points carry no names. Use it to count the different organisation charts that look different from the top, ignoring who sits where.

### unlabeled_connected_graph_count

**In plain words:** Counts the distinct shapes of networks in which every point can reach every other, when the points carry no names. Use it to see how many different one-piece layouts exist for a given number of stations.

### unlabeled_forest_count

**In plain words:** Counts the distinct shapes of loop-free networks that may fall into several pieces, when the points carry no names. Use it to see how many different ways a set of unnamed stations can be joined without any ring.

### labeled_even_graph_count

**In plain words:** Counts the networks on named points in which every point has an even number of links. Use it to count wiring plans where each junction box must have an even number of cables.

### labeled_bicoloured_graph_count

**In plain words:** Counts the networks on named points that come with a choice of two colours for the points, so that no link joins two points of the same colour. Use it to count seating plans of two teams where only rivals are linked.

### domination_polynomial

**In plain words:** Gives a list of whole numbers that tells, for each group size, how many groups of points have every point either inside the group or next to it. Use it to count the ways to place guards so that every room is watched.

### domination_number

**In plain words:** Finds the smallest group of points such that every point is in the group or next to a member. Use it to find the fewest fire stations needed so that every town has one or borders one.

### independent_domination_number

**In plain words:** Finds the smallest group of points that watch all points and where no two members touch each other. Use it to place the fewest sensors that cover a site when two sensors must not sit next to each other.

### vertex_cover_number

**In plain words:** Finds the smallest group of points that touches every link of a network. Use it to choose the fewest cameras at road junctions so that every road is watched.

### matching_number

**In plain words:** Finds the largest number of links you can pick so that no two picked links share a point. Use it to see how many pairs of workers and tasks you can match at the same time.

### maximum_matching

**In plain words:** Gives one largest set of links that share no point, as a list of pairs. Use it to get an actual pairing, such as which mentor meets which student, and not only how many pairs exist.

### hosoya_index

**In plain words:** Counts all the ways to pick links that share no point, including the choice to pick none. Use it to compare how flexibly two networks can be paired up, for example two possible plans for dance partners.

### edge_cover_number

**In plain words:** Finds the fewest links that together touch every point of a network. Use it to plan the smallest set of flights that reaches every airport on a map. It has no answer when a point has no link.

### eccentricity

**In plain words:** Tells you how far the farthest point is from a chosen point, counted in steps along links. Use it to see how many stops a passenger needs at most when starting from one station.

### center

**In plain words:** Finds the points from which the farthest point is as near as it can be. Use it to pick the best place for a shared warehouse so that the longest delivery trip is short.

### periphery

**In plain words:** Finds the points that are as far from the others as any point can be. Use it to spot the most remote stations of a rail network, which are the hardest to reach.

### is_bipartite

**In plain words:** Answers yes or no: can you split the points into two teams so that every link joins one team to the other? It says yes when the network has no ring of odd length.

### odd_girth

**In plain words:** Finds the length of the shortest ring that has an odd number of links. Use it to learn how soon a two-team split breaks, for example in a plan of who may sit next to whom.

### hyper_wiener_index

**In plain words:** Gives one score for how spread out a connected network is, by adding up a measure of the trip length between every pair of points. Use it to compare the compactness of two molecule or road layouts.

### degree_distance

**In plain words:** Gives one score for a connected network that adds up trip lengths between pairs of points, weighted by how many links the two points have. Use it to compare how well hubs are spread across two layouts.

### gutman_index

**In plain words:** Gives one score for a connected network that adds up trip lengths between pairs of points, weighted by the product of their link counts. Use it to compare layouts where busy hubs far apart should count more.

### flow_polynomial

**In plain words:** Gives a list of whole numbers that lets you count how to send a steady flow along every link, with no link left at rest. Use it to count valid loads on a pipe network when each junction must balance.

### reliability_polynomial

**In plain words:** Gives a list of whole numbers that tells how likely a network stays fully connected when each link works with the same chance. Use it to judge how safe a set of cable routes is against random cuts.
