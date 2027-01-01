# The running list of model families. One line a family; the map comes from here.
# today: W a working set, T thin, N nothing (coverage.py says what each has). gen: built, exists, script, or empty.
# plan: open from the start; draw, nobody has tuned near it, so the keeper draws the closed ten from these; files, stays with the files we have.
# data: (name, url, licence class), where the class is ship, ask, no (the licence forbids a converted sample) or held (kept for a sealed check).
CB, OR = 'https://commalab.di.unipi.it/datasets/', 'http://people.brunel.ac.uk/~mastjjb/jeb/orlib/'
CSP, HF = 'https://www.csplib.org/Problems/', 'https://huggingface.co/datasets/int128/industrial-mip-bench'
IMB = ('industrial-mip-bench', HF, 'ship')
F = [
 # group, family, today, plan, gen, who needs it, what makes it hard, data, fork example
 ('Energy and utilities', [
  ('Unit commitment', 'W', 'open', 'built', 'Grid operators, power traders', 'Many near-equal units; starts and minimum times tie the hours together',
   [('CommaLab', CB + 'uc/', 'used'), IMB, ('pglib-uc', 'https://github.com/power-grid-lib/pglib-uc', 'held')], 'first'),
  ('Capacity expansion', 'W', 'files', '', 'Grid planners', 'Huge LPs with few integers and wide number ranges',
   [('jump-dev', 'https://github.com/jump-dev/open-energy-modeling-benchmarks', 'held')], ''),
  ('Storage dispatch', 'T', 'open', '', 'Batteries, hydro plants', 'Long chains of hours, and many schedules of equal cost', [IMB], 'later'),
  ('Generator maintenance', 'T', 'open', '', 'Power plants, airlines, rail', 'Outage weeks that look alike, on top of a commitment model', [], ''),
  ('Gas supply and networks', 'T', 'files', '', 'Gas grid operators', 'Compressors that switch; pressure losses cut into pieces', [('GasLib', 'https://gaslib.zib.de/', 'ship')], ''),
  ('Water and pumps', 'N', 'draw', '', 'Water utilities', 'Equal pumps that switch, and tank levels over the day', [('Pump scheduling', 'https://lopez-ibanez.eu/ps_instances', 'ask')], 'later'),
  ('Transmission switching', 'N', 'draw', '', 'Grid operators', 'Big-M on voltage angles leaves the bound weak', [('Distributional MIPLIB', 'https://ml-guided-milp.github.io/distributional-miplib/WF_OTS.html', 'held')], ''),
 ]),
 ('Logistics and networks', [
  ('Fixed-charge networks', 'W', 'open', 'script', 'Freight, telecom', 'Weak bound between flow and the arc it pays for', [('CommaLab networks', CB + 'mmcf/', 'ask')], ''),
  ('Facility location', 'T', 'open', 'built', 'Warehouses, stations, server rooms', 'Weak or many links between customer and site', [('OR-Library', OR + 'capinfo.html', 'used')], 'later'),
  ('Median and covering sites', 'T', 'open', 'script', 'Ambulances, cell towers', 'Many sites do equally well', [('OR-Library', OR + 'pmedinfo.html', 'ship')], ''),
  ('Telecom and multicommodity', 'T', 'open', 'script', 'Network operators', 'Capacity in modules, many commodities', [('SNDlib', 'http://sndlib.put.poznan.pl/networks.overview.action', 'ask')], ''),
  ('Steiner trees', 'N', 'open', '', 'Cable and pipe layout, chips', 'Connectivity needs cuts that are found on demand', [('SteinLib', 'https://steinlib.zib.de/', 'ask')], 'first'),
  ('Vehicle routing', 'T', 'open', 'script', 'Deliveries, field service', 'Subtours by big-M, and vehicles that are alike', [('CVRPLIB', 'https://galgos.inf.puc-rio.br/cvrplib/index.php/en/cvrp/instances', 'ask'), IMB], ''),
  ('Inventory routing', 'N', 'draw', '', 'Fuel, gas, groceries', 'Routes and stock levels over many days', [('Coelho', 'https://www.leandro-coelho.com/instances/inventory-routing/', 'ask')], ''),
  ('Hub location', 'N', 'draw', '', 'Parcels, airlines', 'Flows with four indices make huge LPs', [('OR-Library', OR + 'phubinfo.html', 'ship')], ''),
  ('Multi-stage supply chains', 'N', 'draw', '', 'Manufacturers', 'Parts lists, minimum lots and long horizons', [('SAP CellphoneCo', 'https://github.com/SAP-samples/ibp-sop-benchmarks-milp-cellphoneco', 'held')], ''),
  ('Load consolidation', 'N', 'draw', '', 'Retail, trucking', 'One column a path, few loads a truck', [('Distributional MIPLIB', 'https://ml-guided-milp.github.io/distributional-miplib/middle-mile-consolidation-network-design.html', 'held')], ''),
 ]),
 ('Production', [
  ('Lot sizing', 'N', 'open', 'script', 'Factories, food, chemicals', 'Setups are nearly free in the LP; known cuts repair that', [], 'first'),
  ('Job shop, one machine', 'T', 'open', 'script', 'Workshops', 'Order by big-M gives almost no bound', [('JSPLIB', 'https://github.com/tamy0612/JSPLIB', 'ask'), ('OR-Library', OR + 'wtinfo.html', 'ship'), IMB], 'avoid'),
  ('Parallel machines, flow shops', 'N', 'open', 'script', 'Workshops, print, semiconductors', 'Machines that are alike', [('OR-Library', OR + 'flowshopinfo.html', 'ship')], ''),
  ('Time-indexed schedules', 'N', 'open', 'script', 'Workshops, construction', 'Good bound, but large and degenerate LPs', [IMB], ''),
  ('Project scheduling', 'T', 'open', '', 'Construction, engineering', 'Shared resources over a long horizon', [('PSPLIB', 'https://www.om-db.wi.tum.de/psplib/getdata.php?mode=sm', 'ask')], ''),
  ('Batch processes', 'N', 'open', 'script', 'Chemicals, pharma', 'Tanks, batches and a fine time grid', [], ''),
  ('Blending and pooling', 'T', 'open', '', 'Fuel, feed, steel', 'Minimum amounts, and products of two unknowns cut into pieces', [('MINLPLib', 'https://www.minlplib.org/', 'ship')], ''),
  ('Cutting stock', 'N', 'open', 'script', 'Paper, steel, glass', 'Rolls that are alike', [('ESICUP', 'https://github.com/ESICUP/datasets', 'ship'), ('BPPLIB', 'https://github.com/mdelorme2/BPPLIB', 'no')], 'first'),
  ('Open-pit mining', 'T', 'open', '', 'Mines', 'Very many precedences, few resources', [('MineLib', 'https://minelib.org/', 'no')], 'later'),
 ]),
 ('People and timetables', [
  ('Crew pairing', 'W', 'files', 'script', 'Airlines, railways', 'Very wide and degenerate', [('rcsp-benchmark', 'https://github.com/BartvanRossum/rcsp-benchmark', 'ship'), ('COR@L pairings', 'https://coral.ise.lehigh.edu/data-sets/set-partitioning-data/', 'ask')], 'avoid'),
  ('Staff rosters', 'N', 'draw', '', 'Hospitals, shops, call centres', 'Rules on sequences of shifts, and staff who are alike', [('Curtois', 'https://schedulingbenchmarks.org/nrp', 'ask'), ('ROMSOC', 'https://github.com/ROMSOC/benchmarks-mip-rail-scheduling', 'ship')], 'later'),
  ('Course and exam timetables', 'T', 'open', 'script', 'Universities', 'Dense conflicts and many soft wishes', [('ITC 2019', 'https://www.itc2019.org/', 'ask')], ''),
  ('Rail lines and timetables', 'T', 'open', 'script', 'Railways, transit', 'Times that repeat make the LP bound zero', [('TimPassLib', 'https://timpasslib.aalto.fi/', 'ask')], 'avoid'),
  ('Sports leagues', 'N', 'draw', '', 'Leagues, broadcasters', 'Weak bound, and teams that are alike', [], ''),
  ('Operating rooms', 'N', 'draw', '', 'Hospitals', 'Rooms and days that are alike; overtime', [('CHOIR', 'https://www.utwente.nl/en/choir/research/benchmark-orscheduling', 'ask')], ''),
 ]),
 ('Packing, assignment, graphs', [
  ('Knapsacks, several rows', 'W', 'open', 'exists', 'Budgets, project choice', 'Large trees with a small gap', [('OR-Library', OR + 'mknapinfo.html', 'ship')], ''),
  ('Set covering', 'T', 'open', 'script', 'Inspection, crews, sensors', 'Many covers of equal cost', [('OR-Library', OR + 'scpinfo.html', 'ship')], ''),
  ('Bin packing', 'T', 'open', 'script', 'Trucks, cloud servers', 'Bins that are alike, and a gap below one bin', [('OR-Library', OR + 'binpackinfo.html', 'ship')], 'first'),
  ('2D and 3D packing', 'T', 'files', '', 'Containers, furniture', 'Either-or of four sides by big-M', [('ESICUP', 'https://github.com/ESICUP/datasets', 'ship')], ''),
  ('Generalised assignment', 'T', 'open', 'script', 'Jobs to machines or staff', 'Tight knapsacks side by side', [('OR-Library', OR + 'gapinfo.html', 'ship')], ''),
  ('Cloud placement', 'N', 'draw', '', 'Cloud operators', 'Balance over many resources at once', [('ML4CO', 'https://www.ecole.ai/2021/ml4co-competition', 'ask')], 'later'),
  ('Quadratic assignment', 'N', 'open', 'script', 'Plant layout, keyboards', 'The linear form has a poor bound', [('QAPLIB', 'https://coral.ise.lehigh.edu/data-sets/qaplib/qaplib-problem-instances-and-solutions/', 'ask')], ''),
  ('Colouring', 'N', 'open', 'script', 'Radio frequencies, exams', 'Colours can be swapped', [('DIMACS', 'https://mat.tepper.cmu.edu/COLOR/instances.html', 'ask')], ''),
  ('Stable sets and cuts', 'T', 'open', 'script', 'Networks, statistics', 'Weak edge rows', [('Biq Mac', 'https://biqmac.aau.at/biqmaclib.html', 'ask')], ''),
 ]),
 ('Money and choice', [
  ('Portfolio with buy-in limits', 'N', 'draw', '', 'Funds', 'Minimum holdings and a cap on names', [], ''),
  ('Auctions', 'N', 'draw', '', 'Spectrum, transport tenders', 'Bids that overlap in many items', [('Ecole generator', 'https://doc.ecole.ai/py/en/stable/reference/instances.html', 'ship')], ''),
  ('Assortment and pricing', 'N', 'draw', '', 'Retail, airlines', 'Choice models with products of unknowns', [('Topaloglu', 'https://people.orie.cornell.edu/huseyin/research/rm_datasets/rm_datasets.html', 'ask')], ''),
  ('Land and forestry', 'T', 'files', '', 'Forest and conservation agencies', 'Neighbouring plots exclude each other', [], ''),
 ]),
 ('Health and learning', [
  ('Kidney exchange', 'N', 'open', '', 'Transplant programmes', 'Very many cycles, and equal matches', [('Glasgow', 'https://researchdata.gla.ac.uk/1878/', 'ship'), ('KidneyExchange.jl', 'https://github.com/jeremyomer/KidneyExchange.jl', 'ship')], 'first'),
  ('Neural-network checks', 'N', 'draw', '', 'Safety cases for learned models', 'Big-M in layers', [('VNN-COMP', 'https://github.com/VNN-COMP/vnncomp2026_benchmarks', 'ship')], ''),
  ('Decision trees', 'N', 'draw', '', 'Medicine, credit', 'Big-M on data, and branches that can be swapped', [('Optimal trees', 'https://github.com/LucasBoTang/Optimal_Classification_Trees', 'ship')], ''),
  ('Sparse regression', 'N', 'draw', '', 'Statistics', 'Big-M on coefficients', [('best-subset', 'https://github.com/ryantibs/best-subset', 'no')], ''),
 ]),
 ('Uncertainty and logic', [
  ('On/off links with big-M', 'W', 'open', 'exists', 'Almost every business model', 'Links that hold nothing in the LP', [], ''),
  ('Two-stage scenarios', 'N', 'open', 'script', 'Planning under risk', 'Copies of one model that share a few decisions', [('SIPLIB', 'https://www2.isye.gatech.edu/~sahmed/siplib/', 'ask')], ''),
  ('Robust models', 'N', 'draw', '', 'Planning under risk', 'Dense extra rows for the worst case', [('robust-optimization.com', 'https://robust-optimization.com/', 'ask')], ''),
  ('Piecewise-linear costs', 'N', 'draw', '', 'Tariffs, volume discounts, energy', 'Pieces need an order that the LP ignores', [], ''),
  ('Semi-continuous amounts', 'N', 'draw', '', 'Blending, trading, energy', 'Either zero or at least a minimum', [], ''),
 ]),
 ('Small and brutal', [
  ('Market split', 'N', 'open', 'script', 'A test of number theory', 'Equations with big numbers; the LP says nothing', [], ''),
  ('Parity puzzles', 'T', 'files', '', 'A test of logic', 'Even-or-odd rules hidden in inequalities', [], ''),
  ('Magic squares', 'T', 'files', '', 'A test of logic', 'All different, by big-M', [('CSPLib', CSP + 'prob019/', 'ask')], ''),
  ('Covering designs, Steiner triples', 'N', 'draw', '', 'Lotteries, test plans', 'Extreme symmetry', [('CSPLib', CSP + 'prob028/', 'ask')], ''),
  ('Golomb rulers', 'N', 'draw', '', 'Antennas, sampling', 'Bound far below the answer', [('CSPLib', CSP + 'prob006/', 'ask')], ''),
  ('Golfers and block designs', 'N', 'draw', '', 'Tournaments, trials', 'Extreme symmetry', [('CSPLib', CSP + 'prob010/', 'ask')], ''),
  ('Linear ordering', 'N', 'draw', '', 'Rankings, economics', 'Cubically many rows, tight but slow', [('LOLIB', 'https://grafo.etsii.urjc.es/optsicom/lolib.html', 'ask')], ''),
  ('Cipher trails', 'N', 'draw', '', 'Cryptography', 'Exclusive-or through many rounds', [], ''),
  ('Graph bandwidth', 'N', 'draw', '', 'Matrix reordering', 'Bound far below the answer', [], ''),
 ]),
]
# Families of LPs, from T-01a2c5c5. Two fields more: domain, which forms have a generator of their own (all of F: mip), and kin,
# the families on the same side of the split. Every family of F also has its relaxation, on its own side.
# plan: open and draw as above, in a lottery after that of F; follow, goes with its kin of F, whether that is closed, open or waiting.
# The keeper closes at most five of LP, those that follow counted, and at most two of a kind: KIND, or the first field.
KIND = {'Money and choice': 'Money', 'Health and learning': 'Health'}
OPF = ('PGLib-OPF', 'https://github.com/power-grid-lib/pglib-opf', 'held')
POSTS = ('POSTS', 'http://users.iems.northwestern.edu/~jrbirge/html/dholmes/post.html', 'held')
LP = [
 # group, family, today, plan, gen, who needs it, what makes it hard, data, fork example, domain, kin
 ('Energy and utilities', 'Multi-period dispatch', 'T', 'open', '', 'Grid operators, energy planners', 'Long chains of hours that a few limits tie together', [], 'first', 'lp', ['Storage dispatch', 'Capacity expansion']),
 ('Uncertainty and logic', 'Two-stage stochastic LPs', 'N', 'open', '', 'Planning under risk', 'Many blocks that share a few dense columns', [POSTS], '', 'lp', ['Two-stage scenarios']),
 ('Logistics and networks', 'Continuous multicommodity flow', 'T', 'open', '', 'Network operators', 'Many networks that share the room on their arcs', [], '', 'lp', ['Telecom and multicommodity']),
 ('Production', 'Production and inventory', 'N', 'open', '', 'Factories with one site', 'A staircase of periods', [], '', 'lp', ['Lot sizing']),
 ('Health and learning', 'Regression with absolute errors', 'N', 'open', '', 'Statistics', 'A few dense columns and many short ones', [], '', 'lp', []),
 ('Energy and utilities', 'Network power flow', 'N', 'follow', '', 'Grid operators', 'Voltage angles tie the whole grid together', [OPF], '', 'lp', ['Transmission switching']),
 ('Money and choice', 'Portfolios with tail risk', 'N', 'follow', '', 'Funds', 'A dense row for each scenario', [], '', 'lp', ['Portfolio with buy-in limits']),
 ('Money and choice', 'Airline seat control', 'N', 'follow', '', 'Airlines, hotels', 'Many products share a few flights', [('Product-based ALP', 'https://data.mendeley.com/datasets/tn2dzcjmkr/1', 'held')], '', 'lp', ['Assortment and pricing']),
 ('Health and learning', 'Sparse recovery', 'N', 'follow', '', 'Imaging, statistics', 'A dense matrix with more columns than rows', [], '', 'lp', ['Sparse regression']),
 # The eight free ones: the first field is the kind that the keeper closes at most two of.
 ('Networks', 'Optimal transport', 'N', 'draw', '', 'Logistics, statistics', 'Far more columns than rows, and very degenerate', [], '', 'lp', []),
 ('Networks', 'Dynamic traffic', 'N', 'draw', '', 'Road operators', 'A network copied over time, and ties', [], '', 'lp', []),
 ('Networks', 'Networks with losses', 'N', 'draw', '', 'Water, power, currency', 'Flow that changes on its way', [], '', 'lp', []),
 ('Decisions', 'Markov decision processes', 'N', 'draw', '', 'Maintenance, queues', 'Rows that nearly depend on each other', [], '', 'lp', []),
 ('Decisions', 'Zero-sum games', 'N', 'draw', '', 'Security, auctions', 'Fully dense', [], '', 'lp', []),
 ('Decisions', 'Efficiency analysis', 'N', 'draw', '', 'Hospitals, banks', 'Few dense rows, solved for each unit', [], '', 'lp', []),
 ('Money', 'Cash-flow matching', 'N', 'draw', '', 'Pension funds', 'A chain of dates with many bonds', [], '', 'lp', []),
 ('Health', 'Radiotherapy dose plans', 'N', 'draw', '', 'Hospitals', 'A large, fairly dense matrix with many ties', [('TROTS', 'https://sebastiaanbreedveld.nl/trots', 'held')], '', 'lp', []),
]
# What the draw of 30 December 2026 opened is below. Of the families that are still `draw` or `follow` some are closed: nobody writes a generator for
# them or tunes near them.
OPENED = {'Covering designs, Steiner triples', 'Hub location', 'Transmission switching', 'Assortment and pricing', 'Robust models', 'Sparse regression', 'Operating rooms',
 'Network power flow', 'Airline seat control', 'Sparse recovery', 'Optimal transport', 'Dynamic traffic', 'Networks with losses', 'Zero-sum games', 'Efficiency analysis', 'Radiotherapy dose plans'}
# These had files alone and get a generator too.
WRITTEN = {'2D and 3D packing'}
from more import MORE, MORE_LP
# The generators that are written, by their names in crates/mip-torture/src/application/. The 29 before these are `built` or `script` above.
CODE = {'Travelling salesman tours': 'travelling-salesman', '2D and 3D packing': 'packing', 'Graph partitioning and clustering': 'partitioning', 'Fleet and tail assignment': 'fleet-assignment',
 'Investment with economies of scale': 'scale-investment', 'Survivable and tree networks': 'tree-network', 'Pickup and delivery': 'pickup-delivery', 'Assembly line balancing': 'assembly-line',
 'Personnel tasks and appointments': 'personnel-tasks', 'Queens and lines on a board': 'board', 'Low-autocorrelation sequences': 'sequences', 'Logic design and diagnosis': 'logic-design',
 'Covering designs, Steiner triples': 'covering-design', 'Hub location': 'hub-location', 'Transmission switching': 'transmission-switching', 'Assortment and pricing': 'assortment-pricing',
 'Robust models': 'robust-selection', 'Sparse regression': 'sparse-regression', 'Operating rooms': 'operating-rooms', 'Error-correcting codes': 'error-correcting-code', 'Chance constraints': 'chance-constraints',
 'Unit commitment': 'unit-commitment', 'Storage dispatch': 'storage-dispatch', 'Generator maintenance': 'generator-maintenance', 'Fixed-charge networks': 'fixed-charge-network', 'Facility location': 'facility-location',
 'Median and covering sites': 'median-sites', 'Telecom and multicommodity': 'multicommodity', 'Steiner trees': 'steiner-tree', 'Vehicle routing': 'vehicle-routing', 'Lot sizing': 'lot-sizing', 'Job shop, one machine': 'job-shop',
 'Parallel machines, flow shops': 'parallel-machines', 'Time-indexed schedules': 'time-indexed', 'Project scheduling': 'project-scheduling', 'Batch processes': 'batch-process', 'Blending and pooling': 'blending',
 'Cutting stock': 'cutting-stock', 'Open-pit mining': 'open-pit', 'Course and exam timetables': 'course-timetable', 'Rail lines and timetables': 'periodic-timetable', 'Set covering': 'covering', 'Bin packing': 'bin-packing',
 'Generalised assignment': 'assignment', 'Quadratic assignment': 'quadratic-assignment', 'Colouring': 'colouring', 'Stable sets and cuts': 'stable-set', 'Kidney exchange': 'kidney-exchange', 'Two-stage scenarios': 'scenarios', 'Market split': 'market-split'}
CODE |= {'Arc routing': 'arc-routing', 'Berths and ship loading': 'berth-allocation', 'Interdiction and rival sites': 'interdiction', 'Car sequencing': 'car-sequencing', 'Slabs and tanks': 'shared-containers', 'Process synthesis': 'process-synthesis', 'Runway and sequence gaps': 'sequence-gaps', 'Matching with preferences': 'preference-matching', 'Exact covers and tilings': 'exact-cover', 'Closest strings and proteins': 'closest-string', 'Tabular data protection': 'table-protection', 'Latin squares': 'latin-square', 'Birkhoff decomposition': 'birkhoff-decomposition'}
# Of the linear programs, by T-01a2c5c5.
LP_CODE = {'Multi-period dispatch': 'multi-period-dispatch', 'Two-stage stochastic LPs': 'two-stage-recourse', 'Continuous multicommodity flow': 'continuous-multicommodity', 'Production and inventory': 'production-inventory', 'Regression with absolute errors': 'absolute-regression', 'Optimal transport': 'optimal-transport', 'Minimum-cost flow and transportation': 'minimum-cost-flow', 'Networks with losses': 'lossy-network', 'Zero-sum games': 'zero-sum-game', 'Efficiency analysis': 'efficiency-analysis', 'Sparse recovery': 'sparse-recovery', 'Radiotherapy dose plans': 'radiotherapy-dose', 'Network power flow': 'network-power-flow', 'Dynamic traffic': 'dynamic-traffic', 'Control over a horizon': 'control-horizon', 'Structures at their limit load': 'limit-load', 'Airline seat control': 'seat-control', 'Diets, feed and refinery blends': 'diet-and-blends', 'Manpower and training': 'manpower-and-training', 'Farm and forest sectors': 'farm-and-forest', 'Sector and economy planning': 'economy-planning'}
def state(name, plan): return 'open' if name in OPENED | WRITTEN else plan
F = [(g, [(f[0], f[1], state(f[0], f[2])) + f[3:] for f in v]) for g, v in F]
LP = [(f[0], f[1], f[2], state(f[1], f[3])) + f[4:] for f in LP]
SHUT = {f[0] for _, v in F for f in v if f[2] == 'draw'} | {f[1] for f in LP if f[3] in ('draw', 'follow')}
# The families that came after the draw, open unless a close kin (their last field) isn't: `hold` has no generator.
for f in MORE: next(v for g, v in F if g == f[0]).append((f[1], f[2], 'hold' if f[-1] in SHUT else f[3]) + f[4:-1])
LP += [f[:3] + ('hold' if f[-1] in SHUT else f[3],) + f[4:-1] for f in MORE_LP]
LP = [f[:4] + ('built' if f[1] in LP_CODE else f[4],) + f[5:] for f in LP]
assert all((f[3] == 'open') == (f[1] in LP_CODE) for f in LP)
F = [(g, [f[:3] + ('built' if f[0] in CODE else 'exists' if f[3] == 'exists' else '',) + f[4:] for f in v]) for g, v in F]
assert not set(CODE) - {f[0] for _, v in F for f in v} and all(f[2] == 'open' for _, v in F for f in v if f[0] in CODE)
if __name__ == '__main__':
    import collections
    a = [f for _, v in F for f in v]; c = collections.Counter
    print(len(a), 'families', dict(c(f[1] for f in a)), dict(c(f[2] for f in a)))
    print('open:', dict(c(f[3] or 'to write' for f in a if f[2] == 'open')), '; by today', dict(c(f[1] for f in a if f[2] == 'open')))
    print('drawn from:', len([f for f in a if f[2] == 'draw']), dict(c(f[1] for f in a if f[2] == 'draw')))
    for g, v in F: print(f'  {g:30}', len(v), {k: sum(f[2] == k for f in v) for k in ('open', 'draw', 'files', 'hold')})
    print('first examples:', [f[0] for f in a if f[7] == 'first'])
    print('no public data:', [f[0] for f in a if not f[6]])
    d = [x for f in a for x in f[6]]; print(len({x[0] for x in d}), 'sources', dict(c(k for _, _, k in {(x[0], x[1], x[2]) for x in d})))
    l = [f[1:] for f in LP]; print(len(l), 'LP families', dict(c(f[2] for f in l)), 'free, by kind', dict(c(f[0] for f in LP if f[3] == 'draw')))
    names = {f[0] for f in a} | {f[0] for f in l}; assert len(names) == len(a) + len(l) and all(k in names for f in l for k in f[9])
    plans = {f[0]: f[2] for f in a}; assert all(plans[k] not in ('draw', 'hold') for f in l if f[2] == 'open' for k in f[9])
