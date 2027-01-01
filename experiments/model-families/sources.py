# Which family holds each entry of five outside catalogues, checked against their index pages. Run: python3 sources.py PAGES,
# a folder with orlib.html (https://people.brunel.ac.uk/~mastjjb/jeb/info.html), csplib.html (https://www.csplib.org/Problems/) and gams.html
# (https://www.gams.com/latest/gamslib_ml/libhtml/), which aren't kept here.
# Entries: o: OR-Library (lower case), c: CSPLib number, g: GAMS Model Library name (MIP, LP and RMIP models), w: Williams' Model Building, q: QOBLIB.
import html, os, re, sys, collections
H = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, H); sys.dont_write_bytecode = True
from families import F, LP
from more import MORE, MORE_LP  # families.py has them too
M = {
 'Unit commitment': 'o:unit commitment; g:magic; w:tariff rates; g:poutil',
 'Capacity expansion': 'g:turkpow', 'Storage dispatch': 'g:sddp; w:hydro power', 'Gas supply and networks': 'g:ccoil bchoil',
 'Fixed-charge networks': 'o:fixed charge transportation|network flow: single commodity, concave costs, single source, uncapacitated; g:bchfcnet trnsindic; q:network design',
 'Facility location': 'o:capacitated warehouse location|uncapacitated warehouse location|capacitated facility location|capacitated warehouse location, single source|facility location and pricing|multi-stage uncapacitated facility location|simple plant location|p-median with users preferences; c:34; g:cbenders solmpool solnpool; w:distribution 2|decentralisation',
 'Median and covering sites': 'o:p-median - uncapacitated|p-median - capacitated|p-median|capacitated vertex p-centre|maximum cover|weber (continuous) location|multi-source weber|(r|p)-centroid problem; c:72',
 'Telecom and multicommodity': 'g:relief; q:topology', 'Steiner trees': 'o:euclidean steiner problem|rectilinear steiner problem|steiner problem in graphs|prize collecting steiner tree; q:steiner tree packing; c:48',
 'Vehicle routing': 'o:fixed areas|fixed routes|period routing|single period|site-dependent multi-trip period routing|sparse feasibility graph|two-echelon|site-dependent vehicle routing|site-dependent vehicle routing with time windows|multi compartment commodity heterogeneous fixed fleet vrp with time windows|vehicle routing|vehicle routing with intermediate replenishment facilities (vrpirf)|vehicle routing with three-dimensional loading constraints|vehicle routing: multi-depot|vehicle routing: multi-depot with time windows|vehicle routing: period routing with time windows|vehicle routing: single period with time windows; c:86 83; g:cvrp thai thaix; q:vehicle routing; w:milk collection|lost baggage distribution',
 'Inventory routing': 'o:inventory routing|inventory routing over a finite periodic planning horizon', 'Hub location': 'o:p-hub|capacitated hub location with modular links|uncapacitated r-allocation p-hub median',
 'Multi-stage supply chains': 'o:supply management; c:47; g:mrp2 pdi paperco', 'Load consolidation': 'o:moving products between location pairs: cross-docking versus direct-shipping; ',
 'Lot sizing': 'o:lot sizing|lot streaming; c:40 58; g:prodplan stockcc prodsch prodschx; w:factory planning 2',
 'Job shop, one machine': 'o:common due date|job shop|open shop|weighted tardiness|weighted tardiness with sequence-dependent setup|sequential ordering; c:73',
 'Parallel machines, flow shops': 'o:flow shop|hybrid reentrant shop|multiprocessor task scheduling in multistage hybrid flowshops|transfer line balancing; g:flowshop nemhaus',
 'Time-indexed schedules': 'o:order acceptance and scheduling; c:59; g:tvcsched', 'Project scheduling': 'o:resource constrained project scheduling; c:61; g:rcpsp',
 'Blending and pooling': 'g:food; w:food manufacture 2', 'Cutting stock': 'c:116 2; g:bchstock cutstock',
 'Open-pit mining': 'o:ore selection; g:openpit; w:opencast mining|mining', 'Crew pairing': 'o:crew scheduling|set partitioning|resource constrained|bus driver scheduling; c:22',
 'Staff rosters': 'o:workforce scheduling; c:69 87; g:nurses', 'Course and exam timetables': 'o:timetabling; c:30 64 92 4 13 46',
 'Rail lines and timetables': 'c:78; g:lop', 'Sports leagues': 'o:traveling tournament; c:11 26 68; q:sports tournament',
 'Operating rooms': '', 'Knapsacks, several rows': 'o:multi-demand multidimensional|multidimensional|knapsack sharing|multi-choice, multidimensional knapsack|quadratic knapsack|quadratic multiple knapsack; c:133; g:knapsack bchmknap',
 'Set covering': 'o:set covering', 'Bin packing': 'o:one-dimensional|bin-packing and scheduling instances with special constraints|two-constraint bin packing; c:31; g:binpacking',
 '2D and 3D packing': 'o:two-dimensional|boxes on shelves|container loading|container loading with weight restrictions|assortment problem|constrained guillotine|constrained non-guillotine|strip packing|unconstrained guillotine|unequal circles|unequal rectangles|two-dimensional cutting/packing: non-rectangular items; c:9 132; g:boxpacking tablelayout',
 'Generalised assignment': 'o:generalised assignment problem; g:gapmin', 'Cloud placement': 'c:90',
 'Quadratic assignment': 'o:quadratic assignment|biquadratic assignment|single row facility layout', 'Colouring': 'o:graph colouring|bandwidth colouring|frequency assignment; c:70 16',
 'Stable sets and cuts': 'o:maxcut|maximum clique|unconstrained binary quadratic programming|map labelling|graph planarization|matching|maximum diversity|maxmin diversity|equitable dispersion|minimum differential dispersion|quadratic programming; c:74; g:maxcut; q:independent set',
 'Portfolio with buy-in limits': 'o:multiple periods|absolute return portfolios|market neutral portfolios; g:tba cmo qp5; q:portfolio; c:65', 'Auctions': 'c:63',
 'Assortment and pricing': '', 'Land and forestry': '',
 'Robust models': 'g:rotdk', 'Two-stage scenarios': 'o:stochastic integer programming|stochastic programming; c:77; ', 'Piecewise-linear costs': 'g:trnspwl trnspwlx absmip',
 'Market split': 'c:49; q:market split; w:market sharing; g:marilyn', 'Magic squares': 'c:19 23 57 41 21; g:alphamet',
 'Covering designs, Steiner triples': 'c:44 45 25', 'Golomb rulers': 'c:6 7', 'Golfers and block designs': 'c:10 28', 'Linear ordering': 'o:linear ordering; c:39',
 'Graph bandwidth': 'o:antibandwidth|cyclic antibandwidth|cutwidth|vertex separation',
 'Water network design': '', 'Travelling salesman tours': 'o:travelling salesman|travelling salesman with time windows|period salesman|hamiltonian cycle|multiple objective travelling salesman; c:75; g:bchtsp tsp5 tsp2ltx awktsp tsp42 tsp1 tsp2 tsp3 tsp4 fiveleap swath',
 'Arc routing': '', 'Pickup and delivery': 'o:dial-a-ride vehicle routing|vehicle routing: single period with pick-ups and deliveries|vehicle routing: single period with time windows and pick-ups and deliveries; c:60 82',
 'Fleet and tail assignment': 'o:airport capacity; c:115; g:railcirc; w:car rental 2', 'Berths and ship loading': 'c:8',
 'Survivable and tree networks': 'o:capacitated minimal spanning tree|edge-weighted k-cardinality tree|quadratic minimum spanning tree|survivable fixed telecommunication network design; c:56 71',
 'Interdiction and rival sites': 'o:competitive facility location|competitive facility location and design|complementarity', 'Assembly line balancing': 'o:assembly line balancing', 'Car sequencing': 'c:1 131',
 'Slabs and tanks': 'c:38 51', 'Process synthesis': 'g:nonsharp reaction', 'Investment with economies of scale': 'g:westmip yemcem korpet copper andean alum vietman mexsd fertd dicegrid',
 'Runway and sequence gaps': 'o:aircraft landing', 'Personnel tasks and appointments': 'o:shift minimization personnel task; c:89 91 62', 'Matching with preferences': 'g:stablem',
 'Graph partitioning and clustering': 'o:equitable partitioning problem|capacitated clustering|maximally diverse grouping|min-cut clustering (graph partitioning)|matrix decomposition|corporate structuring|order batching|order batching and sequencing|min-max order batching|joint order batching and picker routing in inventories; c:66',
 'Exact covers and tilings': 'c:12 14', 'Index tracking': 'o:index tracking', 'Bids with volume discounts': 'g:bidpwl bidsos bid',
 'Closest strings and proteins': 'g:csp; w:protein folding|protein comparison', 'Classifiers with few errors': 'g:mws clad', 'Tabular data protection': 'g:cta',
 'Logic design and diagnosis': 'o:satisfiability; c:42 43; w:logical design', 'Latin squares': 'c:3 67; g:latin', 'Low-autocorrelation sequences': 'c:5 84 76; g:lrs; q:low autocorrelation',
 'Error-correcting codes': 'c:33 36 55', 'Extremal graphs and labellings': 'c:15 17 50 52 53', 'Birkhoff decomposition': 'q:birkhoff',
 'Queens and lines on a board': 'c:29 32 54 79 80 110; g:queens knights coex coexx cube cubesoln; w:noughts and crosses',
 'Multi-period dispatch': 'g:tabora markov', 'Two-stage stochastic LPs': 'o:stochastic linear programming; g:spbenders1 spbenders2 spbenders3 spbenders4 spbenders5 airsp lands kand prodsp aircraft clearlak srkandw srpchase',
 'Continuous multicommodity flow': 'o:network flow - multicommodity; g:phosdis msm', 'Production and inventory': 'g:robert ajax uimp whouse prodmix ampl; w:factory planning 1',
 'Regression with absolute errors': 'o:time series forecasting; g:imsl; w:curve fitting', 'Airline seat control': 'o:revenue management; w:yield management', 'Portfolios with tail risk': 'g:port',
 'Efficiency analysis': 'o:data envelopment analysis; g:dea; w:efficiency analysis',
 'Minimum-cost flow and transportation': 'o:network flow|network flow - single commodity|assignment|assignment problem|multiple objective shortest path; g:netgen trnsport sroute asyncloop tgridmix trnsgrid feasopt1 senstran gussgrid gussex1 embmiex1 allbases danwolfe decomp epscm; w:distribution 1|car rental 1',
 'Diets, feed and refinery blends': 'g:diet blend marco fawley ibm1; w:refinery optimisation|food manufacture 1', 'Manpower and training': 'g:sparta jobt; w:manpower planning',
 'Farm and forest sectors': 'g:indus89 indus iswnm demo1 agreste nebrazil egypt tfordy tforss china paklive sarf mine; w:farm planning|agricultural pricing',
 'Sector and economy planning': 'g:orani dinam pak mexls mexss shale ferts; w:economic planning',
}
OUT = {  # entries with no family, and why
 'a set of files or a method, not a model': 'o:linear programming|integer (and mixed-integer) programming|multiobjective optimisation; g:asyncincbi epscmmip icut badmip rdata',
 'not an LP or a MIP': 'o:nonlinear programming|semidefinite programming',
 'a planning puzzle that is a search over states': 'c:18 20 27 35 37 81 88 85; g:cross',
 'a single small design with products': 'g:dice dicex', 'one small demonstration': 'w:optimising a constraint',
 'a sum over triples or words without a use of its own': 'c:24',
}
def titles(pages):
    s = html.unescape(re.sub(r'<(script|style).*?</\1>', ' ', open(f'{pages}/orlib.html', errors='replace').read(), flags=re.S))
    o = {re.sub(r'[^\x20-\x7e]', '', re.sub(r'\s+', ' ', re.sub(r'<[^>]+>', '', t))).strip().lower() for t in re.findall(r'<a\s[^>]*href[^>]*>(.*?)</a>', s, flags=re.S | re.I)}
    c = {str(int(n)) for n in re.findall(r'prob(\d+)', open(f'{pages}/csplib.html').read())}
    g = set()
    for r in re.findall(r'<tr.*?</tr>', open(f'{pages}/gams.html', errors='replace').read(), flags=re.S):
        d = [re.sub(r'\s+', ' ', re.sub(r'<[^>]+>', ' ', x)).strip() for x in re.findall(r'<td.*?</td>', r, flags=re.S)]
        if any(re.search(r'\b(MIP|LP|RMIP)\b', x) for x in d[3:4]): g.add(d[1])
    w = set('food manufacture 1|food manufacture 2|factory planning 1|factory planning 2|manpower planning|refinery optimisation|mining|farm planning|economic planning|decentralisation|curve fitting|logical design|market sharing|opencast mining|tariff rates|hydro power|noughts and crosses|optimising a constraint|distribution 1|distribution 2|agricultural pricing|efficiency analysis|milk collection|yield management|car rental 1|car rental 2|lost baggage distribution|protein folding|protein comparison'.split('|'))
    q = set('market split|low autocorrelation|birkhoff|steiner tree packing|sports tournament|portfolio|independent set|network design|vehicle routing|topology'.split('|'))
    return {'o': o - {'', 'here', 'j e beasley', 'j.e.beasley'}, 'c': c, 'g': g, 'w': w, 'q': q}
def read(m):
    d = collections.defaultdict(list)
    for f, t in m.items():
        for part in filter(None, map(str.strip, t.split(';'))):
            k, rest = part.split(':', 1); rest = rest.replace('(r|p)', '(r@p)')
            for x in ([y.replace('@', '|') for y in rest.split('|')] if k in 'owq' else rest.split()): d[k, x.strip()].append(f)
    return d
if __name__ == '__main__':
    T, d, x = titles(sys.argv[1]), read(M), read(OUT)
    names = {f[0] for _, v in F for f in v} | {f[1] for f in LP}
    assert len(names) == sum(len(v) for _, v in F) + len(LP), 'a name twice'
    print('not a family:', [f for f in M if f not in names]); print('kin that is not in the list:', [f[-1] for f in MORE + MORE_LP if f[-1] and f[-1] not in names])
    for k, t in T.items():
        a, b = {e for q, e in d if q == k}, {e for q, e in x if q == k}
        print(k, 'entries', len(t), 'in a family', len(a & t), 'left out', len(b & t), 'both', sorted(a & b), '\n  UNASSIGNED', sorted(t - a - b), '\n  UNKNOWN', sorted((a | b) - t))
    print('in two families:', {e: v for e, v in d.items() if len(v) > 1})
    print('families that no catalogue has:', sorted(names - set(sum(d.values(), []))))
    new = {f[1] for f in MORE + MORE_LP}; print('entries that only the new families hold:', sum(all(f in new for f in v) for (k, e), v in d.items() if e in T[k]))
