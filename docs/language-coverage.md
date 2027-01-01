# Language function coverage

The check compares the functions in the C header with the names in each language's source. The table explains names that differ. Functions still to be added are listed in [the gap list](../tools/language_gaps.txt); each entry names the languages that lack the function. VB.NET calls the C# assembly directly, so it shares that assembly's functions. Single-language coverage tests check each binding in more detail. There are 36 plain function gaps across the languages (each function and language pair counts once), above the task limit of fifteen. They remain in the list for later work.

| language | function | reason |
| --- | --- | --- |
| perl | graph_empty | the name is Graph::empty |
| perl | graph_from_edges | the name is Graph::from_edges |
| perl | graph_path | the name is Graph::path |
| perl | graph_cycle | the name is Graph::cycle |
| perl | graph_complete | the name is Graph::complete |
| perl | graph_complete_bipartite | the name is Graph::complete_bipartite |
| perl | graph_star | the name is Graph::star |
| perl | graph_wheel | the name is Graph::wheel |
| perl | graph_hypercube | the name is Graph::hypercube |
| perl | graph_grid | the name is Graph::grid |
| perl | graph_petersen | the name is Graph::petersen |
| ada | adjacency_spectrum_f32 | the name is Float_Spectrum.Adjacency_Spectrum |
| ada | laplacian_spectrum_f32 | the name is Float_Spectrum.Laplacian_Spectrum |
| ada | signless_laplacian_spectrum_f32 | the name is Float_Spectrum.Signless_Laplacian_Spectrum |
| ada | normalized_laplacian_spectrum_f32 | the name is Float_Spectrum.Normalized_Laplacian_Spectrum |
