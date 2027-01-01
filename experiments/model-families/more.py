# Families that the literature has and families.py lacked on 30 December 2026. All are open: they came after the list that the keeper draws from.
# `hold` names the family of the draw that is close kin: no generator until the keeper has named the families that open, and none
# after that unless the kin is among them.
# Same fields as in families.py (group, family, today, plan, gen, who, hard, data, fork example), then hold.
MORE = [
 ('Energy and utilities', 'Water network design', 'N', 'open', '', 'Water and heat utilities', 'Pipe sizes from a list, and pressure losses cut into pieces', [], '', 'Water and pumps'),
 ('Logistics and networks', 'Travelling salesman tours', 'N', 'open', '', 'Drilling, picking, sales visits', 'One tour: subtours by order variables or by flow', [], 'first', ''),
 ('Logistics and networks', 'Arc routing', 'N', 'open', '', 'Waste collection, snow, meters', 'The demand sits on streets; a connected tour needs many rows', [], '', ''),
 ('Logistics and networks', 'Pickup and delivery', 'N', 'open', '', 'Patient transport, ride sharing, parcels', 'Each load leaves before it arrives, with time windows by big-M', [], '', ''),
 ('Logistics and networks', 'Fleet and tail assignment', 'N', 'open', '', 'Airlines, railways, car rental', 'Aircraft types on a network copied over time', [], 'first', ''),
 ('Logistics and networks', 'Berths and ship loading', 'N', 'open', '', 'Ports, shipping lines', 'Ships in space and time, either-or by big-M', [], '', ''),
 ('Logistics and networks', 'Survivable and tree networks', 'N', 'open', '', 'Telecom, power distribution', 'Trees with limits on depth or load, and two separate paths', [], '', ''),
 ('Logistics and networks', 'Interdiction and rival sites', 'N', 'open', '', 'Security, retail', 'A second player whose best reply is written as rows with big-M', [], '', ''),
 ('Production', 'Assembly line balancing', 'N', 'open', '', 'Car and electronics plants', 'Bin packing with precedence, and stations that are alike', [], 'first', ''),
 ('Production', 'Car sequencing', 'N', 'open', '', 'Car plants', 'Rules on every window of a sequence; few feasible orders', [], '', ''),
 ('Production', 'Slabs and tanks', 'N', 'open', '', 'Steel, chemicals, ships', 'Items that may share a container only with some others', [], '', ''),
 ('Production', 'Process synthesis', 'N', 'open', '', 'Chemicals, heat recovery', 'Which units exist, on top of heat and mass balances', [], '', ''),
 ('Production', 'Investment with economies of scale', 'N', 'open', '', 'Steel, fertiliser, energy', 'Plant sizes with fixed charges over periods and regions', [], '', ''),
 ('Production', 'Runway and sequence gaps', 'N', 'open', '', 'Airports, paint shops', 'Gaps that depend on the order, by big-M', [], '', ''),
 ('People and timetables', 'Personnel tasks and appointments', 'N', 'open', '', 'Clinics, ground crews', 'Fixed tasks for few qualified people', [], '', ''),
 ('People and timetables', 'Matching with preferences', 'N', 'open', '', 'Schools, residencies', 'Stability needs a row for every pair', [], '', ''),
 ('Packing, assignment, graphs', 'Graph partitioning and clustering', 'N', 'open', '', 'Districts, chips, data', 'Parts that can be swapped, and products of two unknowns', [], 'first', ''),
 ('Packing, assignment, graphs', 'Exact covers and tilings', 'N', 'open', '', 'Districts, tournaments, puzzles', 'Every item exactly once: few feasible points', [], '', ''),
 ('Money and choice', 'Index tracking', 'N', 'open', '', 'Funds', 'Few names that must follow many', [], '', 'Portfolio with buy-in limits'),
 ('Money and choice', 'Bids with volume discounts', 'N', 'open', '', 'Purchasing', 'Prices that step with the amount', [], '', 'Piecewise-linear costs'),
 ('Health and learning', 'Closest strings and proteins', 'N', 'open', '', 'Biology', 'The worst case over many strings, with equal answers', [], '', ''),
 ('Health and learning', 'Classifiers with few errors', 'N', 'open', '', 'Medicine, credit', 'One big-M row for each data point', [], '', 'Decision trees'),
 ('Health and learning', 'Tabular data protection', 'N', 'open', '', 'Statistics offices', 'Tables whose sums must hold, with up-or-down choices', [], '', ''),
 ('Uncertainty and logic', 'Chance constraints', 'N', 'open', '', 'Planning under risk', 'A share of the scenarios may fail: big-M for each', [], '', 'Robust models'),
 ('Uncertainty and logic', 'Logic design and diagnosis', 'N', 'open', '', 'Circuits, verification', 'Satisfiability written as rows; the LP says one half', [], '', ''),
 ('Small and brutal', 'Latin squares', 'N', 'open', '', 'Trial design, fibre networks', 'Assignment in three directions', [], '', ''),
 ('Small and brutal', 'Low-autocorrelation sequences', 'N', 'open', '', 'Radar, communication', 'Products of unknowns; the bound is far below', [], '', ''),
 ('Small and brutal', 'Error-correcting codes', 'N', 'open', '', 'Communication, test plans', 'Extreme symmetry', [], '', 'Covering designs, Steiner triples'),
 ('Small and brutal', 'Extremal graphs and labellings', 'N', 'open', '', 'Mathematics', 'Any relabelling is another answer', [], '', 'Golomb rulers'),
 ('Small and brutal', 'Birkhoff decomposition', 'N', 'open', '', 'Switches, data centres', 'Few permutations that add up to a matrix', [], '', ''),
 ('Small and brutal', 'Queens and lines on a board', 'N', 'open', '', 'Mathematics', 'Large cliques that overlap', [], '', ''),
]
# LP: the fields of LP in families.py, then hold.
MORE_LP = [
 ('Logistics and networks', 'Minimum-cost flow and transportation', 'N', 'open', '', 'Logistics', 'Network matrices with many equal bases', [], '', 'lp', [], 'Optimal transport'),
 ('Production', 'Diets, feed and refinery blends', 'N', 'open', '', 'Food, feed, fuel', 'Few dense rows with numbers of different sizes', [], '', 'lp', ['Blending and pooling'], ''),
 ('People and timetables', 'Manpower and training', 'N', 'open', '', 'Armies, hospitals', 'Stocks of staff that carry over periods', [], '', 'lp', [], ''),
 ('Production', 'Farm and forest sectors', 'N', 'open', '', 'Ministries, farms', 'Regions with activities and seasons, joined by markets', [], '', 'lp', [], ''),
 ('Production', 'Sector and economy planning', 'N', 'open', '', 'Ministries, industry', 'Input and output between sectors over time', [], '', 'lp', [], ''),
 ('Health and learning', 'Structures at their limit load', 'N', 'open', '', 'Civil engineers', 'Equilibrium equations on a mesh', [], '', 'lp', [], ''),
 ('Uncertainty and logic', 'Control over a horizon', 'N', 'open', '', 'Vehicles, plants', 'Banded dynamics solved again and again', [], '', 'lp', [], ''),
]
