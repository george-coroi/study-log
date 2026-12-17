/* Orbit: the whole app (timer, tasks, topics, plan, habits, grades, stats, settings, the pixel world). Loaded by index.html. */
(function () {
  'use strict';

  var KEY = 'study-log-v1';
  var BOARDS = ['', 'AQA', 'Edexcel', 'OCR', 'WJEC Eduqas', 'WJEC', 'CCEA', 'Other'];
  var DAY_NAMES = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
  var LEVELS = ['Not started', 'Shaky', 'Getting there', 'Confident', 'Nailed it'];
  var VIEWS = ['study', 'tasks', 'topics', 'plan', 'orbit', 'grades', 'stats', 'games', 'settings'];
  var TILES = 60;   // timer ring: one square tile per minute-mark
  var introUntil = Date.now() + 900; // bars fill in once on first render only

  /* OCR GCSE (9-1) Gateway Science A: Biology A (J247), Chemistry A (J248), Physics A (J249).
     Module and sub-topic codes and titles from the "Summary of content" tables of the OCR specifications. */
  var OCR = {
    Biology: [
      ['B1', 'Cell level systems', [['B1.1', 'Cell structures'], ['B1.2', 'What happens in cells (and what do cells need)?'], ['B1.3', 'Respiration'], ['B1.4', 'Photosynthesis']]],
      ['B2', 'Scaling up', [['B2.1', 'Supplying the cell'], ['B2.2', 'The challenges of size']]],
      ['B3', 'Organism level systems', [['B3.1', 'Coordination and control: the nervous system'], ['B3.2', 'Coordination and control: the endocrine system'], ['B3.3', 'Maintaining internal environments']]],
      ['B4', 'Community level systems', [['B4.1', 'Ecosystems']]],
      ['B5', 'Genes, inheritance and selection', [['B5.1', 'Inheritance'], ['B5.2', 'Natural selection and evolution']]],
      ['B6', 'Global challenges', [['B6.1', 'Monitoring and maintaining the environment'], ['B6.2', 'Feeding the human race'], ['B6.3', 'Monitoring and maintaining health']]]
    ],
    Chemistry: [
      ['C1', 'Particles', [['C1.1', 'The particle model'], ['C1.2', 'Atomic structure']]],
      ['C2', 'Elements, compounds and mixtures', [['C2.1', 'Purity and separating mixtures'], ['C2.2', 'Bonding'], ['C2.3', 'Properties of materials']]],
      ['C3', 'Chemical reactions', [['C3.1', 'Introducing chemical reactions'], ['C3.2', 'Energetics'], ['C3.3', 'Types of chemical reactions'], ['C3.4', 'Electrolysis']]],
      ['C4', 'Predicting and identifying reactions and products', [['C4.1', 'Predicting chemical reactions'], ['C4.2', 'Identifying the products of chemical reactions']]],
      ['C5', 'Monitoring and controlling chemical reactions', [['C5.1', 'Monitoring chemical reactions'], ['C5.2', 'Controlling reactions'], ['C5.3', 'Equilibria']]],
      ['C6', 'Global challenges', [['C6.1', 'Improving processes and products'], ['C6.2', 'Organic chemistry'], ['C6.3', 'Interpreting and interacting with Earth systems']]]
    ],
    Physics: [
      ['P1', 'Matter', [['P1.1', 'The particle model'], ['P1.2', 'Changes of state'], ['P1.3', 'Pressure']]],
      ['P2', 'Forces', [['P2.1', 'Motion'], ['P2.2', 'Newton’s laws'], ['P2.3', 'Forces in action']]],
      ['P3', 'Electricity', [['P3.1', 'Static and charge'], ['P3.2', 'Simple circuits']]],
      ['P4', 'Magnetism and magnetic fields', [['P4.1', 'Magnets and magnetic fields'], ['P4.2', 'Uses of magnetism']]],
      ['P5', 'Waves in matter', [['P5.1', 'Wave behaviour'], ['P5.2', 'The electromagnetic spectrum'], ['P5.3', 'Wave interaction']]],
      ['P6', 'Radioactivity', [['P6.1', 'Radioactive emissions'], ['P6.2', 'Uses and hazards']]],
      ['P7', 'Energy', [['P7.1', 'Work done'], ['P7.2', 'Power and efficiency']]],
      ['P8', 'Global challenges', [['P8.1', 'Physics on the move'], ['P8.2', 'Powering Earth'], ['P8.3', 'Beyond Earth']]]
    ]
  };
  /* Other subjects: Pearson Edexcel. Maths is GCSE 1MA1 (its own N, A, R, G, P, S references), written for the Higher tier. Further Maths is the Level 2 Extended Mathematics
     Certificate 7M20. Computer Science is GCSE 1CP2. French is GCSE 1FR1 (first assessed 2026; the specification names six contexts but no official sub-topics, so those lists are a study guide).
     Italian is GCSE 1IN0 (official themes and topics). German is GCSE 1GN1 (built like French); Japanese is GCSE 1JA0 (built like Italian). Geography (8035) and Business (8132) are AQA, below in the same list. Grammar and skills groups are a study guide built from the specifications. Check against your own copy and use Edit list to change anything.
     Each entry is [code, title, topics]; ids get a per-subject prefix so they never clash with the science lists. */
  var OTHER = {
    'Maths': [
      ['Y9 Aut', 'Year 9 Autumn term', [['U1', 'Solving equations (CGP p32–33)'], ['U2', 'Decimals (CGP p9–10)'], ['U3', 'Trigonometry in 2D (not sine and cosine rules) (CGP p145–149, 153–154)'], ['U4', 'Linear graphs (CGP p64–70)'], ['U5', 'Area and volume 1 (CGP p127–131)'], ['U6', 'Standard form (CGP p19–20)']]],
      ['Y9 Spr', 'Year 9 Spring term', [['U7', 'Indices (CGP p25–26)'], ['U8', 'Representing and analysing data 1'], ['U9', 'Area and volume 2'], ['U10', 'Congruence and similarity (CGP p121–123)'], ['U11', 'Formulae (CGP p34–35)'], ['U12', 'Trigonometry in 3D']]],
      ['Y9 Sum', 'Year 9 Summer term', [['U13', 'Sets and probability 1 (CGP p161–162, 169–170)'], ['U14', 'Expanding, factorising and solving quadratic equations (CGP p38–41)'], ['U15', 'Transformations (CGP p123–124)'], ['U16', 'Compound measures (CGP p104–106)'], ['U17', 'Constructions and loci (CGP p136–138)']]],
      ['Y10 Aut', 'Year 10 Autumn term', [['U18', 'Surds (CGP p30–31)'], ['U19', 'Graphs (CGP p72–78)'], ['U20', 'Quadratic formula and completing the square'], ['U21', 'Approximations (CGP p14–16)'], ['U22', 'Fractions, percentages and proportional change (CGP p6–9, 98–100)'], ['U23', 'Simultaneous equations (CGP p56–57)']]],
      ['Y10 Spr', 'Year 10 Spring term', [['U24', 'Trigonometry 2 (CGP p148–152)'], ['U25', 'Representing, interpreting and analysing data 2 (CGP p183–186)'], ['U26', 'Probability 2 (CGP p166–168)'], ['U27', 'Sequences (CGP p46, 53)']]],
      ['Y10 Sum', 'Year 10 Summer term', [['U28', 'Inequalities (CGP p50–52)'], ['U29', 'Rates of change (CGP p82–86)'], ['U30', 'Functions (CGP p60)'], ['U31', 'Circle theorems (CGP p116–118)'], ['U32', 'Ratio, direct and inverse proportion (CGP p89–95)']]],
      ['Y11 Aut', 'Year 11 Autumn term', [['U33', 'Histograms'], ['U34', 'Transformations of functions (CGP p78)'], ['U35', 'Algebraic fractions and algebraic proof (CGP p45, 58)'], ['U36', 'Vectors (CGP p155–156)']]]
    ],
    'Further Maths': [
      ['F', 'School units (Year 11 Spring)', [['F01', 'Calculus'], ['F02', 'Matrices']]],
      ['N', 'Number', [['N1.1', 'Integer, negative and fractional indices; real numbers'], ['N1.2', 'Surds: exact calculation and rationalising denominators']]],
      ['A', 'Algebra', [['A2.1', 'Simplifying, expanding and factorising, including cubics and the factor theorem'], ['A2.2', 'Algebraic proof'], ['A2.3', 'Functions: asymptotes, domain and range, inverse and composite'], ['A2.4', 'Parallel and perpendicular lines'], ['A2.5', 'Quadratics: roots, turning points, completing the square, discriminant'], ['A2.6', 'Sketching graphs: cubic, quartic, reciprocal, exponential, trigonometric'], ['A2.7', 'Transformations of graphs'], ['A2.8', 'Graphs in real contexts and kinematics'], ['A2.9', 'Gradients and areas under graphs, the trapezium rule'], ['A2.10', 'Circles: equation and tangents'], ['A2.11', 'Solving linear equations, including linear programming'], ['A2.12', 'Solving quadratics, including hidden quadratics'], ['A2.13', 'Simultaneous equations: linear and quadratic'], ['A2.14', 'Inequalities: linear and quadratic']]],
      ['R', 'Ratio, proportion and rates of change', [['R3.1', 'Instantaneous rate of change (no calculus)']]],
      ['G', 'Geometry', [['G4.1', 'Circle theorems and proofs'], ['G4.2', 'Pythagoras and trigonometry in 2D and 3D'], ['G4.3', 'Exact trigonometric values'], ['G4.4', 'Sine and cosine rules, including proofs'], ['G4.5', 'Area = ½ab sin C'], ['G4.6', 'Vectors and vector proofs']]],
      ['P', 'Probability', [['P5.1', 'Listing outcomes: tables, Venn and tree diagrams'], ['P5.2', 'Combined events: independent and dependent'], ['P5.3', 'Conditional probability']]]
    ],
    'Computer Science': [
      ['1', 'Topic 1: Computational thinking (Paper 1)', [['1.1', 'Decomposition and abstraction'], ['1.2', 'Algorithms: flowcharts, pseudocode, trace tables, sorting and searching'], ['1.3', 'Truth tables']]],
      ['2', 'Topic 2: Data (Paper 1)', [['2.1', 'Binary: conversion, addition, shifts, overflow, hexadecimal'], ['2.2', 'Data representation: ASCII, images, sound'], ['2.3', 'Data storage and compression']]],
      ['3', 'Topic 3: Computers (Paper 1)', [['3.1', 'Hardware: CPU, fetch-decode-execute, storage, embedded systems'], ['3.2', 'Software: operating systems and utilities'], ['3.3', 'Programming languages: low and high level, compilers and interpreters']]],
      ['4', 'Topic 4: Networks (Paper 1)', [['4.1', 'Networks: LAN and WAN, protocols, TCP/IP layers, topologies'], ['4.2', 'Network security']]],
      ['5', 'Topic 5: Issues and impact (Paper 1)', [['5.1', 'Environmental issues'], ['5.2', 'Ethical and legal issues'], ['5.3', 'Cybersecurity: threats and protection']]],
      ['6', 'Topic 6: Problem solving with programming (Paper 2, Python)', [['6.1', 'Develop code: read, write, test and fix programs'], ['6.2', 'Constructs: sequence, selection, iteration'], ['6.3', 'Data types and structures'], ['6.4', 'Input and output: files, validation, authentication'], ['6.5', 'Operators'], ['6.6', 'Subprograms: functions and procedures']]]
    ],
    'French': [
      ['1', 'Thematic contexts (1FR1)', [['1.1', 'My personal world'], ['1.2', 'Lifestyle and wellbeing'], ['1.3', 'My neighbourhood'], ['1.4', 'Media and technology'], ['1.5', 'Studying and my future'], ['1.6', 'Travel and tourism']]],
      ['2', 'Subjects to talk and write about', [['2.1', 'Family, friends and relationships'], ['2.2', 'Equality'], ['2.3', 'Physical and mental well-being'], ['2.4', 'Food and drink'], ['2.5', 'Sports'], ['2.6', 'Transport'], ['2.7', 'The natural world and environmental issues'], ['2.8', 'Future opportunities: work and travel'], ['2.9', 'School'], ['2.10', 'Places in town and shopping'], ['2.11', 'Tourist attractions and accommodation'], ['2.12', 'Social media and gaming'], ['2.13', 'Music, TV and film']]],
      ['3', 'Papers and skills', [['3.1', 'Speaking: read aloud and unprepared questions'], ['3.2', 'Speaking: role play (ten settings)'], ['3.3', 'Speaking: picture task and conversation'], ['3.4', 'Listening, including dictation'], ['3.5', 'Reading and translation into English'], ['3.6', 'Writing and translation into French'], ['3.7', 'Vocabulary: 1,700 words (1,200 plus 500 extra)']]],
      ['4', 'Grammar (grouped from the specification)', [['4.1', 'Nouns, articles and adjectives'], ['4.2', 'Pronouns (y, en, plural and relative où, que)'], ['4.3', 'Negatives and question forms'], ['4.4', 'Present tense: regular, irregular and modal verbs'], ['4.5', 'Perfect tense'], ['4.6', 'Imperfect tense'], ['4.7', 'Near future (simple future)'], ['4.8', 'Conditional (full conditional)'], ['4.9', 'Imperative'], ['4.10', 'Comparatives (superlatives)'], ['4.11', 'Prepositions, adverbs and impersonal verbs'], ['4.12', 'Passive, present participle, après avoir']]]
    ],
    'Geography': [
      ['3.1.1', 'Paper 1A: The challenge of natural hazards', [['3.1.1.1', 'Natural hazards'], ['3.1.1.2', 'Tectonic hazards'], ['3.1.1.3', 'Weather hazards: tropical storms and extreme UK weather'], ['3.1.1.4', 'Climate change']]],
      ['3.1.2', 'Paper 1B: The living world', [['3.1.2.1', 'Ecosystems'], ['3.1.2.2', 'Tropical rainforests'], ['3.1.2.3', 'Hot deserts (option)'], ['3.1.2.4', 'Cold environments (option)']]],
      ['3.1.3', 'Paper 1C: Physical landscapes in the UK', [['3.1.3.1', 'UK physical landscapes'], ['3.1.3.2', 'Coastal landscapes (option)'], ['3.1.3.3', 'River landscapes (option)'], ['3.1.3.4', 'Glacial landscapes (option)']]],
      ['3.2.1', 'Paper 2A: Urban issues and challenges', [['U1', 'Urbanisation around the world'], ['U2', 'Case study: a city in an LIC or NEE'], ['U3', 'Case study: a UK city'], ['U4', 'Urban sustainability']]],
      ['3.2.2', 'Paper 2B: The changing economic world', [['E1', 'Development and quality of life around the world'], ['E2', 'Reducing the development gap'], ['E3', 'Case study: rapid development in an LIC or NEE'], ['E4', 'Changes in the UK economy']]],
      ['3.2.3', 'Paper 2C: The challenge of resource management', [['3.2.3.1', 'Resource management: food, water and energy in the UK'], ['3.2.3.2', 'Food (option)'], ['3.2.3.3', 'Water (option)'], ['3.2.3.4', 'Energy (option)']]],
      ['3.3', 'Paper 3: Geographical applications', [['3.3.1', 'Issue evaluation (pre-release resource booklet)'], ['3.3.2', 'Fieldwork: one physical and one human enquiry']]],
      ['3.4', 'Geographical skills', [['SK1', 'Cartographic skills, including OS maps'], ['SK2', 'Graphical skills'], ['SK3', 'Numerical skills'], ['SK4', 'Statistical skills'], ['SK5', 'Using qualitative and quantitative data'], ['SK6', 'Building an enquiry and argument']]]
    ],
    'Business': [
      ['3.1', 'Business in the real world', [['3.1.1', 'The purpose and nature of businesses'], ['3.1.2', 'Business ownership'], ['3.1.3', 'Setting business aims and objectives'], ['3.1.4', 'Stakeholders'], ['3.1.5', 'Business location'], ['3.1.6', 'Business planning'], ['3.1.7', 'Expanding a business']]],
      ['3.2', 'Influences on business', [['3.2.1', 'Technology'], ['3.2.2', 'Ethical and environmental considerations'], ['3.2.3', 'The economic climate'], ['3.2.4', 'Globalisation'], ['3.2.5', 'Legislation'], ['3.2.6', 'The competitive environment']]],
      ['3.3', 'Business operations', [['3.3.1', 'Production processes'], ['3.3.2', 'The role of procurement'], ['3.3.3', 'The concept of quality'], ['3.3.4', 'Good customer service']]],
      ['3.4', 'Human resources', [['3.4.1', 'Organisational structures'], ['3.4.2', 'Recruitment and selection of employees'], ['3.4.3', 'Motivating employees'], ['3.4.4', 'Training']]],
      ['3.5', 'Marketing', [['3.5.1', 'Identifying and understanding customers'], ['3.5.2', 'Segmentation'], ['3.5.3', 'The purpose and methods of market research'], ['3.5.4', 'The marketing mix']]],
      ['3.6', 'Finance', [['3.6.1', 'Sources of finance'], ['3.6.2', 'Cash flow'], ['3.6.3', 'Financial terms and calculations'], ['3.6.4', 'Analysing financial performance']]]
    ],
    'German': [
      ['1', 'Thematic contexts (1GN1)', [['1.1', 'My personal world'], ['1.2', 'Lifestyle and wellbeing'], ['1.3', 'My neighbourhood'], ['1.4', 'Media and technology'], ['1.5', 'Studying and my future'], ['1.6', 'Travel and tourism']]],
      ['2', 'Subjects to talk and write about', [['2.1', 'Family, friends and relationships'], ['2.2', 'Equality'], ['2.3', 'Physical and mental well-being'], ['2.4', 'Food and drink'], ['2.5', 'Sports'], ['2.6', 'Transport'], ['2.7', 'The natural world and environmental issues'], ['2.8', 'Future opportunities: work and travel'], ['2.9', 'School'], ['2.10', 'Places in town and shopping'], ['2.11', 'Tourist attractions and accommodation'], ['2.12', 'Social media and gaming'], ['2.13', 'Music, TV and film']]],
    ],
    'Japanese': [
      ['T1', 'Theme 1: Identity and culture', [['T1.1', 'Who am I?'], ['T1.2', 'Daily life'], ['T1.3', 'Cultural life']]],
      ['T2', 'Theme 2: Local area, holiday and travel', [['T2.1', 'Holidays'], ['T2.2', 'Travel and tourist transactions'], ['T2.3', 'Town, region and country']]],
      ['T3', 'Theme 3: School', [['T3.1', 'What school is like'], ['T3.2', 'School activities']]],
      ['T4', 'Theme 4: Future aspirations, study and work', [['T4.1', 'Using languages beyond the classroom'], ['T4.2', 'Ambitions'], ['T4.3', 'Work']]],
      ['T5', 'Theme 5: International and global dimension', [['T5.1', 'Bringing the world together'], ['T5.2', 'Environmental issues']]],
    ],
    'Italian': [
      ['T1', 'Theme 1: Identity and culture', [['T1.1', 'Who am I?'], ['T1.2', 'Daily life'], ['T1.3', 'Cultural life']]],
      ['T2', 'Theme 2: Local area, holiday and travel', [['T2.1', 'Holidays'], ['T2.2', 'Travel and tourist transactions'], ['T2.3', 'Town, region and country']]],
      ['T3', 'Theme 3: School', [['T3.1', 'What school is like'], ['T3.2', 'School activities']]],
      ['T4', 'Theme 4: Future aspirations, study and work', [['T4.1', 'Using languages beyond the classroom'], ['T4.2', 'Ambitions'], ['T4.3', 'Work']]],
      ['T5', 'Theme 5: International and global dimension', [['T5.1', 'Bringing the world together'], ['T5.2', 'Environmental issues']]],
      ['S', 'Papers and skills', [['S1', 'Listening'], ['S2', 'Speaking: role play'], ['S3', 'Speaking: picture task'], ['S4', 'Speaking: conversation on two themes'], ['S5', 'Reading and translation into English'], ['S6', 'Writing and translation into Italian'], ['S7', 'Vocabulary: high-frequency and topic language']]],
      ['G', 'Grammar (grouped from the specification)', [['G1', 'Nouns, articles and adjectives'], ['G2', 'Comparatives and superlatives'], ['G3', 'Adverbs'], ['G4', 'Pronouns (ci and ne, combined pronouns)'], ['G5', 'Present tense, reflexive and impersonal verbs'], ['G6', 'Perfect tense with avere and essere'], ['G7', 'Imperfect tense'], ['G8', 'Future and conditional (full conditional)'], ['G9', 'Imperatives and the gerund'], ['G10', 'Negatives'], ['G11', 'Prepositions, including contracted forms'], ['G12', 'Conjunctions'], ['G13', 'Numbers, dates and time'], ['G14', 'Subjunctive and passive']]]
    ],
    'History': [
      ['P1A', 'Paper 1: Germany, 1890–1945: Democracy and dictatorship. Part one: Germany and the growth of democracy', [['P1A.1', 'Kaiser Wilhelm II: difficulties in ruling Germany'], ['P1A.2', 'The impact of the First World War'], ['P1A.3', 'Weimar democracy: unrest 1919–23, recovery under Stresemann, Weimar culture']]],
      ['P1B', 'Germany. Part two: Germany and the Depression', [['P1B.1', 'The rise of the Nazis and other extremist parties 1928–32, and Hitler’s appeal'], ['P1B.2', 'The collapse of Weimar democracy'], ['P1B.3', 'The establishment of Hitler’s dictatorship: Reichstag Fire, Enabling Act, Night of the Long Knives']]],
      ['P1C', 'Germany. Part three: The experiences of Germans under the Nazis', [['P1C.1', 'Economic change: employment, rearmament, wartime hardship'], ['P1C.2', 'Social policy: women, young people, education, churches, racial policy, the Final Solution'], ['P1C.3', 'Control: propaganda and censorship, the police state, opposition and resistance']]],
      ['P1D', 'Paper 1: Conflict and tension between East and West, 1945–1972. Part one: The origins of the Cold War', [['P1D.1', 'The end of the Second World War: Yalta, Potsdam, differing ideologies'], ['P1D.2', 'The Iron Curtain and early rivalry: Truman Doctrine, Marshall Plan, Cominform, Comecon, Berlin Blockade']]],
      ['P1E', 'East and West. Part two: The development of the Cold War', [['P1E.1', 'Events in Asia: China, Korea, Vietnam'], ['P1E.2', 'Military rivalry: arms race, NATO and Warsaw Pact, space race'], ['P1E.3', 'The Thaw: Hungary 1956 and the U2 crisis']]],
      ['P1F', 'East and West. Part three: Transformation of the Cold War', [['P1F.1', 'The Berlin Wall and Kennedy’s response'], ['P1F.2', 'The Cuban crisis: Castro, Bay of Pigs, missile crisis'], ['P1F.3', 'Czechoslovakia: Prague Spring and the Brezhnev Doctrine'], ['P1F.4', 'Easing tensions: détente and SALT I']]],
      ['P2A', 'Paper 2: Britain: Health and the people, c1000 to the present day. Part one: Medicine stands still', [['P2A.1', 'Medieval medicine: natural and supernatural ideas, Hippocrates and Galen, the medieval doctor'], ['P2A.2', 'Medical progress: Christianity, hospitals, Islamic medicine, medieval surgery'], ['P2A.3', 'Public health in the Middle Ages: towns, monasteries, the Black Death']]],
      ['P2B', 'Health and the people. Part two: The beginnings of change', [['P2B.1', 'The Renaissance: Vesalius, Paré, Harvey, opposition to change'], ['P2B.2', 'Dealing with disease: treatments, quackery, plague, hospitals, surgeons, John Hunter'], ['P2B.3', 'Prevention of disease: inoculation, Jenner and vaccination']]],
      ['P2C', 'Health and the people. Part three: A revolution in medicine', [['P2C.1', 'Germ Theory: Pasteur, Koch, Ehrlich’s magic bullets'], ['P2C.2', 'A revolution in surgery: anaesthetics, antiseptics, aseptic surgery'], ['P2C.3', 'Public health: industrial towns, cholera, reformers, the 1848 and 1875 Public Health Acts']]],
      ['P2D', 'Health and the people. Part four: Modern medicine', [['P2D.1', 'Modern treatment of disease: pharmaceutical industry, penicillin, antibiotic resistance'], ['P2D.2', 'War, technology and surgery: plastic surgery, blood transfusions, X-rays, transplants, keyhole surgery'], ['P2D.3', 'Modern public health: Booth and Rowntree, Liberal reforms, Beveridge, the NHS, 21st-century healthcare']]],
      ['P2E', 'Paper 2: Elizabethan England, c1568–1603. Part one: Elizabeth’s court and Parliament', [['P2E.1', 'Elizabeth I and her court: character, patronage, key ministers'], ['P2E.2', 'The difficulties of a female ruler: Parliament, marriage and succession, Essex’s rebellion 1601']]],
      ['P2F', 'Elizabethan England. Part two: Life in Elizabethan times', [['P2F.1', 'A Golden Age: living standards, fashions, the gentry, the theatre'], ['P2F.2', 'The poor: causes of poverty, attitudes and government action'], ['P2F.3', 'English sailors: Hawkins, Drake, circumnavigation, Raleigh']]],
      ['P2G', 'Elizabethan England. Part three: Troubles at home and abroad', [['P2G.1', 'Religious matters: Catholics, Puritans, Northern Rebellion, excommunication, missionaries, plots'], ['P2G.2', 'Mary Queen of Scots: the challenge she posed, plots, execution'], ['P2G.3', 'Conflict with Spain: reasons, naval warfare, the Armada']]],
      ['P2H', 'Elizabethan England. Part four: The historic environment (2027 exam: The Spanish Armada)', [['P2H.1', 'The site: location, function, structure and design'], ['P2H.2', 'People connected with the site'], ['P2H.3', 'How the site reflects the culture, values and fashions of the time, and links to the depth study']]]
    ],
    'Design and Technology': [
      ['3.1.1', 'Core: New and emerging technologies', [['3.1.1.1', 'Industry: automation, robotics, tools and equipment'], ['3.1.1.2', 'Enterprise: crowd funding, virtual marketing, co-operatives, fair trade'], ['3.1.1.3', 'Sustainability, people, culture, society and environment'], ['3.1.1.4', 'Production systems: CAD, CAM, FMS, just in time, lean manufacturing'], ['3.1.1.5', 'Critical evaluation: planned obsolescence, design for maintenance, ethics']]],
      ['3.1.2', 'Core: Energy generation and storage', [['3.1.2.1', 'Fossil fuels and nuclear power'], ['3.1.2.2', 'Renewable energy: wind, solar, tidal, hydro, biomass'], ['3.1.2.3', 'Energy storage: pumped storage, alkaline and rechargeable batteries']]],
      ['3.1.3', 'Core: Developments in new materials', [['3.1.3.1', 'Modern materials'], ['3.1.3.2', 'Smart materials'], ['3.1.3.3', 'Composite materials'], ['3.1.3.4', 'Technical textiles']]],
      ['3.1.4', 'Core: Systems approach to designing', [['3.1.4.1', 'Inputs: light, temperature and pressure sensors, switches'], ['3.1.4.2', 'Processes: microcontrollers as counters, timers and decision makers'], ['3.1.4.3', 'Outputs: buzzers, speakers, lamps']]],
      ['3.1.5', 'Core: Mechanical devices', [['3.1.5.1', 'Types of movement: linear, rotary, reciprocating, oscillating'], ['3.1.5.2', 'Levers: first, second and third order'], ['3.1.5.3', 'Linkages: bell cranks, push/pull'], ['3.1.5.4', 'Rotary systems: cams and followers, gear trains, pulleys and belts']]],
      ['3.1.6', 'Core: Materials and their working properties', [['3.1.6.1', 'Papers and boards'], ['3.1.6.2', 'Natural and manufactured timbers'], ['3.1.6.3', 'Metals and alloys'], ['3.1.6.4', 'Polymers: thermoforming and thermosetting'], ['3.1.6.5', 'Textiles: natural, synthetic, blended, woven, non-woven, knitted'], ['3.1.6.6', 'Physical properties: absorbency, density, fusibility, conductivity'], ['3.1.6.7', 'Working properties: strength, hardness, toughness, malleability, ductility, elasticity']]],
      ['3.2', 'Specialist technical principles', [['3.2.1', 'Selection of materials or components'], ['3.2.2', 'Forces and stresses'], ['3.2.3', 'Ecological and social footprint (the six Rs)'], ['3.2.4', 'Sources and origins, life cycle assessment'], ['3.2.5', 'Using and working with materials: properties, modification, shape and form'], ['3.2.6', 'Stock forms, types and sizes'], ['3.2.7', 'Scales of production: prototype, batch, mass, continuous'], ['3.2.8', 'Specialist techniques and processes: tolerances, commercial processes, quality control'], ['3.2.9', 'Surface treatments and finishes']]],
      ['3.3', 'Designing and making principles', [['3.3.1', 'Investigation, primary and secondary data; design brief and specification'], ['3.3.2', 'Environmental, social and economic challenge'], ['3.3.3', 'The work of others: designers and companies'], ['3.3.4', 'Design strategies'], ['3.3.5', 'Communication of design ideas'], ['3.3.6', 'Prototype development'], ['3.3.7', 'Selection of materials and components'], ['3.3.8', 'Tolerances'], ['3.3.9', 'Material management'], ['3.3.10', 'Specialist tools and equipment'], ['3.3.11', 'Specialist techniques and processes']]],
      ['NEA', 'Non-exam assessment (contextual challenge)', [['NEA.A', 'A: Identifying and investigating design possibilities'], ['NEA.B', 'B: Producing a design brief and specification'], ['NEA.C', 'C: Generating design ideas'], ['NEA.D', 'D: Developing design ideas'], ['NEA.E', 'E: Realising design ideas (making the prototype)'], ['NEA.F', 'F: Analysing and evaluating']]]
    ]
  };
  var ID_PREFIX = { 'Geography': 'GE-', 'Business': 'BU-', 'German': 'DE-', 'Japanese': 'JA-', 'Maths': 'MA-', 'Further Maths': 'XM-', 'Computer Science': 'CS-', 'French': 'FR-', 'Italian': 'IT-', 'History': 'HI-', 'Design and Technology': 'DT-' };
  var SPEC_NOTE = {
    'Biology': 'OCR Gateway Science A (J247).', 'Chemistry': 'OCR Gateway Science A (J248).', 'Physics': 'OCR Gateway Science A (J249).',
    'Maths': 'Pearson Edexcel GCSE Mathematics 1MA1, Higher tier, in your school’s scheme of work order (Year 9 to 11). Page numbers are the CGP Complete Revision and Practice book.',
    'Further Maths': 'Pearson Edexcel Level 2 Extended Mathematics Certificate 7M20. The references are the specification’s own.',
    'Computer Science': 'Pearson Edexcel GCSE Computer Science 1CP2. Topics 1 to 5 are Paper 1; Topic 6 is Paper 2 (Python).',
    'French': 'Pearson Edexcel GCSE French 1FR1, Higher tier (first assessed 2026). The specification gives six contexts and a loose list of subjects, not official sub-topics, so the other groups are a study guide.',
    'Italian': 'Pearson Edexcel GCSE Italian 1IN0, Higher tier. The themes and topics are the specification’s own; skills and grammar are grouped as a study guide.',
    'History': 'AQA GCSE History 8145. Your four options: Germany 1890–1945 and East–West 1945–72 (Paper 1), Health and the people and Elizabethan England (Paper 2). Part titles are AQA’s; some bullets are shortened.',
    'Geography': 'AQA GCSE Geography 8035. Section numbers are the specification’s own; the urban, economic and skills items are its key ideas, shortened. Your school picks the options: hot deserts or cold environments, two of coasts, rivers and glacial, and one of food, water and energy.',
    'Business': 'AQA GCSE Business 8132. Section numbers are the specification’s own. Paper 1 covers 3.1 to 3.4 (operations and people); Paper 2 covers 3.1, 3.2, 3.5 and 3.6 (marketing and finance).',
    'German': 'Pearson Edexcel GCSE German 1GN1, Higher tier (first assessed 2026). The six thematic contexts and the subjects to talk and write about are the specification’s own.',
    'Japanese': 'Pearson Edexcel GCSE Japanese 1JA0, Higher tier. The five themes and their topics are the specification’s own.',
    'Design and Technology': 'AQA GCSE Design and Technology 8552. Section numbers are the specification’s own. Paper 1 covers 3.1 to 3.3; the NEA is the coursework project.'
  };
  var LISTS = {};
  [OCR, OTHER].forEach(function (g) { Object.keys(g).forEach(function (k) { LISTS[k] = g[k]; }); });
  function seedModules(only) {
    var out = [];
    Object.keys(LISTS).forEach(function (subject) {
      if (only && only.indexOf(subject) < 0) return;
      var pre = ID_PREFIX[subject] || '';
      LISTS[subject].forEach(function (m) {
        out.push({
          id: pre + m[0], subject: subject, code: m[0], title: m[1],
          topics: m[2].map(function (t) { return { id: pre + t[0], code: t[0], title: t[1], level: 0, revised: null }; })
        });
      });
    });
    return out;
  }
  // Ids of the first, unofficial lists (Maths MA1.., Further Maths FM1.., Computer Science CS1.., French FR1.., Italian IT1..). Dropped when nothing in them was rated.
  var RETIRED = ['MA1', 'MA2', 'MA3', 'MA4', 'MA5', 'MA6', 'FM1', 'FM2', 'FM3', 'FM4', 'FM5', 'CS1', 'CS2', 'FR1', 'FR2', 'FR3', 'FR4', 'FR5', 'IT1', 'IT2', 'IT3', 'IT4', 'IT5',
    'MA-N1–9', 'MA-N10–12', 'MA-N13–16', 'MA-A1–7', 'MA-A8–16', 'MA-A17–22', 'MA-A23–25', 'MA-R1–16', 'MA-G1–13', 'MA-G14–23', 'MA-G24–25', 'MA-P1–9', 'MA-S1–6',
    'DE-3', 'DE-4', 'JA-W', 'JA-S', 'JA-G'];   // German and Japanese skills/grammar groups, removed: themes only
  function addMissingLists(st) {   // saves from before a subject's list existed get it added; ratings already saved are left alone
    if (!Array.isArray(st.modules)) st.modules = [];
    st.modules = st.modules.filter(function (m) { return RETIRED.indexOf(m.id) < 0 || (m.topics || []).some(function (t) { return t.level > 0 || t.revised; }); });
    var have = {}; st.modules.forEach(function (m) { have[m.id] = 1; });
    st.modules = st.modules.concat(seedModules().filter(function (m) { return !have[m.id]; }));
  }

  function $(id) { return document.getElementById(id); }
  function uid() { return Date.now().toString(36) + Math.random().toString(36).slice(2, 7); }
  function el(tag, props, kids) {
    var n = document.createElement(tag);
    Object.keys(props || {}).forEach(function (k) {
      if (k === 'class') n.className = props[k];
      else if (k === 'text') n.textContent = props[k];
      else n.setAttribute(k, props[k]);
    });
    (kids || []).forEach(function (c) { n.appendChild(typeof c === 'string' ? document.createTextNode(c) : c); });
    return n;
  }

  /* ---------- state ---------- */
  // Subjects added in Nov 2026, with their exam boards (Computer Science was already on the list and gets its board).
  var NEW_BOARDS = { 'Geography': 'AQA', 'Business': 'AQA', 'Japanese': 'Edexcel', 'German': 'Edexcel', 'Computer Science': 'Edexcel' };
  function defaults() {
    var subjects = ['Maths', 'Further Maths', 'English Literature', 'English Language', 'Italian', 'French', 'History',
      'Design and Technology', 'Computer Science', 'Biology', 'Physics', 'Chemistry', 'Geography', 'Business', 'Japanese', 'German'];
    var acts = ['Coursework', 'Revision', 'Practice questions', 'Past papers', 'Homework'];
    return {
      subjects: subjects.map(function (n, i) { return { id: uid(), name: n, c: i % 6, board: n === 'Biology' || n === 'Chemistry' || n === 'Physics' ? 'OCR' : (NEW_BOARDS[n] || '') }; }),
      activities: acts.map(function (n) { return { id: uid(), name: n }; }),
      tasks: [], chores: [], grades: [], targets: {}, sessions: [], modules: seedModules(), plan: [], habits: [],
      settings: { focus: 25, short: 5, long: 15, every: 4, timerMinutes: 45, staleDays: 14, goalMinutes: 120, subjectsV3: 0, setupDone: 0, colourSeq: subjects.length, gsnake: 0, gbricks: 0, gpong: 0, ggridfill: 0, gsudoku: 0,
        // timetable builder: days as bits (Mon = 1), free time in minutes after midnight, block and break lengths in minutes
        ttDays: 127, ttWdFrom: 1020, ttWdTo: 1200, ttWeFrom: 600, ttWeTo: 780, ttBlock: 45, ttBreak: 10 },
      ui: { mode: 'pomodoro', subjectId: '', activityId: '', view: 'study', topicSubject: 'Biology', topicFilter: 'all', theme: 'system', collapsed: '0', animals: 'all', taskList: 'school', volume: '40', gradeSubject: 'all', palette: 'night', look: 'pixel', subjectsV2: '0', game: 'snake', planView: 'grid', ttSkip: '' },
      timer: null
    };
  }
  // Data arrives from old saves, backup files and other devices. Keep only well-formed records and keep every number inside
  // the range its control allows, so a damaged or hand-edited copy can never crash the page or freeze it in an endless loop.
  var SETTING_RANGES = { focus: [1, 180, 25], short: [1, 60, 5], long: [1, 120, 15], every: [2, 12, 4], timerMinutes: [1, 600, 45], staleDays: [1, 90, 14],
    goalMinutes: [5, 600, 120], ttDays: [0, 127, 127], ttWdFrom: [0, 1440, 1020], ttWdTo: [0, 1440, 1200], ttWeFrom: [0, 1440, 600], ttWeTo: [0, 1440, 780],
    ttBlock: [5, 240, 45], ttBreak: [0, 120, 10] };
  function isObj(x) { return !!x && typeof x === 'object' && !Array.isArray(x); }
  function str(x) { return typeof x === 'string' ? x : ''; }
  function num(x, lo, hi, dflt) { x = typeof x === 'number' ? x : NaN; return isFinite(x) ? Math.min(hi, Math.max(lo, x)) : dflt; }
  function records(a, fix) { return (Array.isArray(a) ? a : []).filter(function (x, i) { return isObj(x) && typeof x.id === 'string' && x.id !== '' && fix(x, i) !== false; }); }
  function sanitise(st) {
    if (!isObj(st.settings)) st.settings = defaults().settings;
    Object.keys(st.settings).forEach(function (k) {
      var r = SETTING_RANGES[k];
      st.settings[k] = r ? Math.round(num(st.settings[k], r[0], r[1], r[2])) : num(st.settings[k], 0, 1e9, 0);
    });
    st.subjects = records(st.subjects, function (s, i) { s.name = str(s.name) || 'Subject'; s.board = str(s.board); if (typeof s.c !== 'number' || !isFinite(s.c) || s.c < 0) s.c = i % 6; });
    st.activities = records(st.activities, function (a) { a.name = str(a.name) || 'Activity'; });
    ['tasks', 'chores'].forEach(function (k) { st[k] = records(st[k], function (t) { t.text = str(t.text); t.done = !!t.done; t.subjectId = str(t.subjectId); }); });
    st.sessions = records(st.sessions, function (x) {
      x.seconds = num(x.seconds, 0, 604800, 0); x.subjectId = str(x.subjectId); x.activityId = str(x.activityId);
      return typeof x.at === 'string' && !isNaN(Date.parse(x.at));
    });
    st.grades = records(st.grades, function (g) {
      g.subjectId = str(g.subjectId); g.kind = str(g.kind) || 'Test'; g.title = str(g.title); g.date = str(g.date); g.grade = Math.round(num(g.grade, 0, 9, 0));
      if (typeof g.marks !== 'number' || !isFinite(g.marks) || typeof g.outOf !== 'number' || !isFinite(g.outOf) || g.outOf <= 0) { g.marks = null; g.outOf = null; }
    });
    st.modules = records(st.modules, function (m) {
      m.subject = str(m.subject);
      m.topics = records(m.topics, function (t) { t.code = str(t.code); t.title = str(t.title); t.level = Math.round(num(t.level, 0, 4, 0)); if (typeof t.revised !== 'string') t.revised = null; });
    });
    st.plan = records(st.plan, function (p) {
      p.day = Math.round(num(p.day, 0, 6, 0)); p.mins = clampMins(p.mins);
      if (typeof p.start === 'number' && isFinite(p.start) && p.start >= 0 && p.start < 1440) p.start = Math.round(p.start); else delete p.start;
      p.subjectId = str(p.subjectId); p.text = str(p.text); p.topicId = str(p.topicId); p.doneWeek = str(p.doneWeek);
      if (p.gen) p.gen = 1; else delete p.gen;
    });
    st.habits = records(st.habits, function (h) {
      h.name = str(h.name);
      h.days = (Array.isArray(h.days) ? h.days : []).filter(function (d) { return typeof d === 'number' && d >= 0 && d <= 6 && d === Math.round(d); });
      h.done = (Array.isArray(h.done) ? h.done : []).filter(function (d) { return typeof d === 'string'; });
      return h.name !== '';
    });
    var tg = {};
    if (isObj(st.targets)) Object.keys(st.targets).forEach(function (k) { var v = st.targets[k]; if (k !== '__proto__' && typeof v === 'number' && v >= 1 && v <= 9) tg[k] = Math.round(v); });
    st.targets = tg;
  }
  function normalise(st) {
    sanitise(st);
    addMissingLists(st);
    // One-time (the flag syncs with settings): add the new subjects and fill in their boards; a subject deleted later stays deleted.
    if (!st.settings.subjectsV3) {
      Object.keys(NEW_BOARDS).forEach(function (n) {
        var have = st.subjects.filter(function (x) { return x.name === n; })[0];
        if (!have) st.subjects.push({ id: uid(), name: n, c: (st.settings.colourSeq++) % 6, board: NEW_BOARDS[n] });
        else if (!have.board) have.board = NEW_BOARDS[n];
      });
      st.settings.subjectsV3 = 1;
    }
  }
  function load() {
    var base = defaults();
    try {
      var raw = localStorage.getItem(KEY);
      if (raw) {
        var d = JSON.parse(raw);
        ['subjects', 'activities', 'tasks', 'chores', 'grades', 'sessions', 'modules', 'plan', 'habits'].forEach(function (k) { if (Array.isArray(d[k])) base[k] = d[k]; });
        if (d.settings) Object.keys(base.settings).forEach(function (k) { if (typeof d.settings[k] === 'number') base.settings[k] = d.settings[k]; });
        if (d.ui) Object.keys(base.ui).forEach(function (k) { if (typeof d.ui[k] === 'string') base.ui[k] = d.ui[k]; });
        if (d.timer && typeof d.timer === 'object') base.timer = d.timer;
        if (d.targets && typeof d.targets === 'object' && !Array.isArray(d.targets)) base.targets = d.targets;
      }
    } catch (e) {}
    if (VIEWS.indexOf(base.ui.view) < 0) base.ui.view = 'study';
    // One-time: make sure the three subjects added later are on the list (older saves lack them).
    if (base.ui.subjectsV2 !== '1') {
      ['Further Maths', 'Italian', 'Design and Technology'].forEach(function (n) {
        if (!base.subjects.some(function (s) { return s.name === n; })) base.subjects.push({ id: uid(), name: n, c: (base.settings.colourSeq++) % 6, board: '' });
      });
      base.ui.subjectsV2 = '1';
    }
    normalise(base);
    return base;
  }
  var S = load();
  window.orbitGames.init({
    best: function (g) { return S.settings['g' + g] || 0; },
    save: function (g, v) { S.settings['g' + g] = v; persist(); },
    game: function () { return S.ui.game; },
    setGame: function (g) { if (S.ui.game !== g) { S.ui.game = g; persist(); } }
  });
  var storageOk = true, wiped = false;
  function persist() {
    if (wiped) return;   // signed out or deleted: nothing may be written back while the page reloads
    S.timer = T;
    try { localStorage.setItem(KEY, JSON.stringify(S)); storageOk = true; }
    catch (e) { storageOk = false; }
    $('storage-warn').hidden = storageOk;
    if (window.studyLogCloud) window.studyLogCloud.changed();
  }

  /* ---------- helpers ---------- */
  function pad(n) { return String(n).padStart(2, '0'); }
  function dkey(d) { return d.getFullYear() + '-' + pad(d.getMonth() + 1) + '-' + pad(d.getDate()); }
  function parseKey(k) { var p = k.split('-').map(Number); return new Date(p[0], p[1] - 1, p[2]); }
  function addDays(d, n) { var x = new Date(d.getFullYear(), d.getMonth(), d.getDate()); x.setDate(x.getDate() + n); return x; }
  function mondayOf(d) { return addDays(d, -((d.getDay() + 6) % 7)); }
  function daysSince(key) { return Math.round((parseKey(dkey(new Date())) - parseKey(key)) / 86400000); }
  function fmtDur(sec) {
    if (sec > 0 && sec < 60) return '<1m';
    var h = Math.floor(sec / 3600), m = Math.floor((sec % 3600) / 60);
    return h ? h + 'h ' + pad(m) + 'm' : m + 'm';
  }
  function fmtCompact(sec) {
    if (sec <= 0) return '–';
    return Math.floor(sec / 3600) + ':' + pad(Math.floor((sec % 3600) / 60));
  }
  function fmtClock(sec) {
    var h = Math.floor(sec / 3600), m = Math.floor((sec % 3600) / 60), s = sec % 60;
    return h ? h + ':' + pad(m) + ':' + pad(s) : pad(m) + ':' + pad(s);
  }
  function byId(list, id) { for (var i = 0; i < list.length; i++) if (list[i].id === id) return list[i]; return null; }
  function subjectLabel(s) { return s.name + (s.board ? ' · ' + s.board : ''); }
  function subjectColour(s) { return s ? 'var(--subj-' + ((s.c || 0) % 6 + 1) + ')' : 'var(--text-3)'; }
  function sessionDay(s) { return dkey(new Date(s.at)); }
  function sumSeconds(list) { return list.reduce(function (a, s) { return a + (s.seconds || 0); }, 0); }
  function fillBar(i) { if (Date.now() < introUntil) i.className = (i.className ? i.className + ' ' : '') + 'fill'; return i; }

  /* ---------- toast and confirm sheet ---------- */
  var toastTimer = null;
  function toast(msg, undo) {
    var t = $('toast'), u = $('toast-undo');
    $('toast-msg').textContent = msg;
    u.hidden = !undo;
    u.onclick = function () { clearTimeout(toastTimer); t.hidden = true; if (undo) undo(); };
    t.hidden = false;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(function () { t.hidden = true; }, 4000);
  }
  function setStatus(msg) { if (msg) toast(msg); }
  var sheetFn = null;
  // hold: the action cannot be undone, so the button has to be held down (motion.js runs the hold and fires "hold").
  function confirmSheet(title, body, okLabel, fn, hold) {
    var d = $('sheet'), b = $('sheet-ok');
    if (!d.showModal) { fn(); return; }
    hold = !!(hold && window.orbitMotion);
    $('sheet-title').textContent = title; $('sheet-body').textContent = body; b.textContent = hold ? 'Hold to ' + okLabel.toLowerCase() : okLabel;
    b.toggleAttribute('data-hold', hold);
    sheetFn = fn; d.showModal();
  }
  function sheetOk() { var f = sheetFn; sheetFn = null; $('sheet').close(); if (f) f(); }
  $('sheet-ok').addEventListener('click', function () { if (!this.hasAttribute('data-hold')) sheetOk(); });
  $('sheet-ok').addEventListener('hold', sheetOk);
  // Plays a one-shot CSS animation class ("nope" shakes a field, "win" celebrates), restarting it if it is already running.
  function pulse(el, c) { if (!el) return; el.classList.remove(c); void el.offsetWidth; el.classList.add(c); setTimeout(function () { el.classList.remove(c); }, 700); }
  $('sheet-cancel').addEventListener('click', function () { sheetFn = null; $('sheet').close(); });
  $('sheet-close').addEventListener('click', function () { sheetFn = null; $('sheet').close(); });
  $('sheet').addEventListener('cancel', function () { sheetFn = null; });

  /* Remove an item from a list and offer Undo. getArr returns the live array. */
  function removeWithUndo(getArr, item, msg, after) {
    var arr = getArr(), i = arr.indexOf(item);
    if (i < 0) return;
    arr.splice(i, 1); persist(); after();
    toast(msg, function () { var a = getArr(); a.splice(Math.min(i, a.length), 0, item); persist(); after(); });
  }

  /* ---------- audio ---------- */
  var audioCtx = null;
  function unlockAudio() {
    try {
      audioCtx = audioCtx || new (window.AudioContext || window.webkitAudioContext)();
      if (audioCtx.state === 'suspended') audioCtx.resume();
    } catch (e) {}
  }
  function beep() {
    if (!audioCtx) return;
    try {
      var t0 = audioCtx.currentTime;
      [0, 0.28, 0.56].forEach(function (d, i) {
        var o = audioCtx.createOscillator(), g = audioCtx.createGain();
        o.type = 'sine'; o.frequency.value = [660, 784, 988][i];
        g.gain.setValueAtTime(0.0001, t0 + d);
        g.gain.exponentialRampToValueAtTime(0.2, t0 + d + 0.03);
        g.gain.exponentialRampToValueAtTime(0.0001, t0 + d + 0.3);
        o.connect(g); g.connect(audioCtx.destination);
        o.start(t0 + d); o.stop(t0 + d + 0.32);
      });
    } catch (e) {}
  }

  /* ---------- timer engine ---------- */
  function targetFor(mode, phase) {
    if (mode === 'stopwatch') return 0;
    if (mode === 'timer') return Math.max(1, S.settings.timerMinutes) * 60;
    var m = phase === 'focus' ? S.settings.focus : phase === 'short' ? S.settings.short : S.settings.long;
    return Math.max(1, m) * 60;
  }
  function newTimer(mode) {
    return { mode: mode, phase: 'focus', running: false, startedAt: 0, elapsedMs: 0, targetSec: targetFor(mode, 'focus'), cycle: 0 };
  }
  var T = isObj(S.timer) && ['pomodoro', 'timer', 'stopwatch'].indexOf(S.timer.mode) >= 0 && ['focus', 'short', 'long'].indexOf(S.timer.phase) >= 0 &&
    [S.timer.elapsedMs, S.timer.startedAt, S.timer.targetSec, S.timer.cycle].every(function (n) { return typeof n === 'number' && isFinite(n) && n >= 0; }) ? S.timer : newTimer(S.ui.mode);
  S.ui.mode = T.mode;

  function elapsed() { return T.elapsedMs + (T.running ? Date.now() - T.startedAt : 0); }
  function hasProgress() { return elapsed() > 0; }
  function isCountdown() { return T.mode !== 'stopwatch'; }
  function isFocus() { return T.mode !== 'pomodoro' || T.phase === 'focus'; }

  function setMode(m) {
    if (hasProgress() || m === T.mode) return;
    T = newTimer(m); S.ui.mode = m;
    persist(); renderTimer(); updateClock();
  }
  function start() {
    unlockAudio();
    if (T.running) return;
    T.running = true; T.startedAt = Date.now();
    persist(); renderTimer(); updateClock();
  }
  function pause() {
    T.elapsedMs = elapsed(); T.running = false;
    persist(); renderTimer(); updateClock();
  }
  function resetCurrent() {
    T.elapsedMs = 0; T.running = false; T.startedAt = 0;
    T.targetSec = targetFor(T.mode, T.phase);
    persist(); renderTimer(); updateClock();
  }
  function advance() {
    if (T.mode === 'pomodoro') {
      if (T.phase === 'focus') { T.cycle++; T.phase = (T.cycle % S.settings.every === 0) ? 'long' : 'short'; }
      else T.phase = 'focus';
    }
    resetCurrent();
  }
  function addSession(sec) {
    var subject = byId(S.subjects, S.ui.subjectId), act = byId(S.activities, S.ui.activityId);
    if (!subject) { toast('Choose a subject first. Add one in Settings if the list is empty.'); pulse($('t-subject'), 'nope'); return false; }
    if (!act) { toast('Choose an activity first.'); pulse($('t-activity'), 'nope'); return false; }
    S.sessions.push({ id: uid(), subjectId: subject.id, activityId: act.id, at: new Date().toISOString(), seconds: sec, mode: T.mode });
    persist(); renderAll();
    pulse($('today-list').firstElementChild, 'win'); pulse($('today-big'), 'win');   // end on a win
    toast(act.name + ' session saved: ' + fmtDur(sec) + ' of ' + subject.name + '.');
    var fresh = newlyUnlocked(sec);
    if (fresh.length) setTimeout(function () { toast('New animal in your pocket zoo: ' + fresh.join(', ') + '.'); }, 2400);
    return true;
  }
  function finishAndSave() {
    if (!isFocus()) { advance(); return; }
    var sec = Math.round(elapsed() / 1000);
    if (isCountdown()) sec = Math.min(sec, T.targetSec);
    if (sec < 1) { toast('Nothing to save yet.'); return; }
    if (addSession(sec)) {
      if (T.mode === 'pomodoro' && sec >= T.targetSec) advance(); else resetCurrent();
    }
  }
  function resetClicked() {
    if (hasProgress() && elapsed() >= 60000) {
      confirmSheet('Discard this session?', 'The time you have logged so far will not be saved.', 'Discard', resetCurrent);
      return;
    }
    resetCurrent();
  }
  function complete() {
    T.elapsedMs = T.targetSec * 1000; T.running = false; T.startedAt = 0;
    beep();
    if (isFocus()) {
      if (addSession(T.targetSec)) advance();
      else { persist(); renderTimer(); updateClock(); }
    } else {
      toast('Break over. Press Start when you are ready to focus.');
      advance();
    }
  }
  function tick() {
    if (T.running && isCountdown() && elapsed() >= T.targetSec * 1000) complete();
    updateClock();
  }
  function updateClock() {
    var sec, el_ = elapsed(), frac;
    if (T.mode === 'stopwatch') { sec = Math.floor(el_ / 1000); frac = (el_ % 3600000) / 3600000; }
    else { sec = Math.ceil(Math.max(0, T.targetSec * 1000 - el_) / 1000); frac = Math.max(0, 1 - el_ / (T.targetSec * 1000)); }
    $('ring').parentNode.style.setProperty('--frac', frac.toFixed(4));   // on the .timer box, where the progress line reads it
    var txt = fmtClock(sec);
    // This runs 4 times a second, so only touch the page when something actually changed.
    var clock = $('clock'), lit = Math.ceil(frac * TILES), g = $('tiles'), tiles = g.children, title = T.running ? txt + ' · Orbit' : 'Orbit';
    if (clock.textContent !== txt) {
      // Each colon gets its own span, so looks with very large numerals can lift it to the middle of the figures.
      clock.textContent = '';
      txt.split(':').forEach(function (part, i) {
        if (i) { var c = document.createElement('span'); c.className = 'colon'; c.textContent = ':'; clock.appendChild(c); }
        clock.appendChild(document.createTextNode(part));
      });
      clock.setAttribute('data-len', txt.length);   // looks with very large numerals size hours down
    }
    if (g._lit !== lit + ':' + tiles.length) {
      g._lit = lit + ':' + tiles.length;
      for (var i = 0; i < tiles.length; i++) tiles[i].setAttribute('class', i < lit ? (i === lit - 1 ? 'on hi' : 'on') : '');
    }
    if (document.title !== title) document.title = title;
    var noSave = isFocus() && el_ < 1000; if ($('b-save').disabled !== noSave) $('b-save').disabled = noSave;   // enable Finish and save once 1s has passed, without a pause
    if (typeof renderNow === 'function' && $('now')) renderNow(txt, frac);
  }

  /* ---------- selects ---------- */
  function fillSelect(sel, items, labelFn, value, blank) {
    sel.textContent = '';
    if (blank) sel.appendChild(el('option', { value: '', text: blank }));
    items.forEach(function (it) { sel.appendChild(el('option', { value: it.id, text: labelFn(it) })); });
    sel.value = value || '';
    if (sel.value !== (value || '')) sel.selectedIndex = 0;
  }
  function fillSelects() {
    if (!byId(S.subjects, S.ui.subjectId)) S.ui.subjectId = S.subjects.length ? S.subjects[0].id : '';
    if (!byId(S.activities, S.ui.activityId)) S.ui.activityId = S.activities.length ? S.activities[0].id : '';
    var noSubj = S.subjects.length ? null : 'No subjects. Add one in Settings';
    var noAct = S.activities.length ? null : 'No activities. Add one in Settings';
    fillSelect($('t-subject'), S.subjects, subjectLabel, S.ui.subjectId, noSubj);
    fillSelect($('t-activity'), S.activities, function (a) { return a.name; }, S.ui.activityId, noAct);
    fillSelect($('m-subject'), S.subjects, subjectLabel, S.ui.subjectId, noSubj);
    fillSelect($('m-activity'), S.activities, function (a) { return a.name; }, S.ui.activityId, noAct);
    var prev = $('task-subject').value;
    fillSelect($('task-subject'), S.subjects, subjectLabel, byId(S.subjects, prev) ? prev : '', 'No subject');
  }

  /* ---------- render: study ---------- */
  function renderTimer() {
    if ($('nx-start')) { $('nx-start').disabled = T.running; $('nx-start').textContent = T.running ? 'Timer running' : 'Start focusing'; }
    ['pomodoro', 'timer', 'stopwatch'].forEach(function (m) {
      var b = $('mode-' + m);
      b.setAttribute('aria-pressed', String(T.mode === m));
      b.disabled = hasProgress() && T.mode !== m;
      b.title = b.disabled ? 'Finish or reset the current session first' : '';
    });
    var brk = T.mode === 'pomodoro' && T.phase !== 'focus';
    $('ring').className = 'ring' + (brk ? ' is-break' : '') + ($('ring').classList.contains('intro') ? ' intro' : '');
    $('phase').textContent = T.mode === 'stopwatch' ? 'Stopwatch' : T.mode === 'timer' ? 'Timer' :
      T.phase === 'focus' ? 'Focus, round ' + ((T.cycle % S.settings.every) + 1) + ' of ' + S.settings.every : T.phase === 'short' ? 'Short break' : 'Long break';
    var dots = $('dots'); dots.textContent = '';
    if (T.mode === 'pomodoro') {
      var filled = T.phase === 'long' ? S.settings.every : T.cycle % S.settings.every;
      for (var i = 0; i < S.settings.every; i++) dots.appendChild(el('i', { class: i < filled ? 'on' : '' }));
    }
    $('cfg-timer').hidden = T.mode !== 'timer';
    $('t-minutes').value = S.settings.timerMinutes;
    $('t-minutes').disabled = hasProgress();
    $('cfg-pomo').hidden = T.mode !== 'pomodoro';
    $('cfg-pomo').textContent = S.settings.focus + ' min focus, ' + S.settings.short + ' min break, ' + S.settings.long + ' min long break after ' + S.settings.every + ' rounds.';
    $('b-start').textContent = T.running ? 'Pause' : (hasProgress() ? 'Resume' : 'Start');
    $('ring').parentNode.setAttribute('data-run', T.running ? '1' : '0');   // looks can show a running session on the timer box
    $('b-save').textContent = isFocus() ? 'Finish and save' : 'Skip break';
    $('b-save').disabled = isFocus() && elapsed() < 1000;
    $('b-reset').disabled = !hasProgress();
    $('t-subject').value = S.ui.subjectId;
    $('t-activity').value = S.ui.activityId;
  }
  // Only topics for subjects on your list. Ratings for removed subjects are kept, so adding the subject back restores them.
  function picked(name) { return S.subjects.some(function (s) { return s.name.toLowerCase() === name.toLowerCase(); }); }
  function myMods() { return S.modules.filter(function (m) { return picked(m.subject); }); }
  function dueCount() {
    var n = 0;
    myMods().forEach(function (m) { m.topics.forEach(function (t) { if (isDue(t)) n++; }); });
    return n;
  }
  // A day counts toward the streak once you have studied STREAK_MIN seconds. Today never breaks it until the day ends.
  var STREAK_MIN = 1800;
  function streaks() {
    var tot = {}, today = dkey(new Date());
    S.sessions.forEach(function (s) { var k = sessionDay(s); tot[k] = (tot[k] || 0) + s.seconds; });
    var ok = function (k) { return (tot[k] || 0) >= STREAK_MIN; };
    var cur = 0, d = new Date();
    if (!ok(today)) d = addDays(d, -1);
    while (ok(dkey(d))) { cur++; d = addDays(d, -1); }
    var best = 0, run = 0, days = Object.keys(tot).filter(ok).sort(), prev = null;
    days.forEach(function (k) { run = prev && dkey(addDays(parseKey(prev), 1)) === k ? run + 1 : 1; if (run > best) best = run; prev = k; });
    return { cur: cur, best: best, doneToday: ok(today) };
  }
  function renderStreak() {
    var s = streaks(), n = s.cur;
    $('streak-big').textContent = n + (n === 1 ? ' day' : ' days');
    $('streak-note').textContent = (s.doneToday ? 'Today counts. ' : (n ? 'Study ' + Math.round(STREAK_MIN / 60) + ' minutes today to keep it going. ' : 'Study ' + Math.round(STREAK_MIN / 60) + ' minutes to start one. ')) + 'Best: ' + Math.max(s.best, n) + (s.best === 1 ? ' day' : ' days') + '.';
  }
  function renderToday() {
    if (typeof renderSide === 'function' && $('wmap')) renderSide();
    renderStreak();
    var today = dkey(new Date());
    var list = S.sessions.filter(function (s) { return sessionDay(s) === today; });
    $('today-big').textContent = fmtDur(sumSeconds(list));
    $('today-date').textContent = new Date().toLocaleDateString(undefined, { weekday: 'long', day: 'numeric', month: 'long' });
    var ul = $('today-list'); ul.textContent = '';
    if (!list.length) ul.appendChild(el('li', { class: 'empty', text: 'No sessions yet today.' }));
    list.slice().sort(function (a, b) { return a.at < b.at ? 1 : -1; }).slice(0, 5).forEach(function (s) {
      var sj = byId(S.subjects, s.subjectId), ac = byId(S.activities, s.activityId), w = new Date(s.at);
      ul.appendChild(el('li', { class: 'row' }, [
        el('i', { class: 'sdot', style: '--c:' + subjectColour(sj) }),
        el('span', { class: 'grow' }, [sj ? sj.name : 'Removed subject', el('span', { class: 'sec', text: (ac ? ac.name : 'Removed activity') + ' · ' + pad(w.getHours()) + ':' + pad(w.getMinutes()) })]),
        el('span', { class: 'val', text: fmtDur(s.seconds) })
      ]));
    });
    var due = dueCount();
    $('due-callout').hidden = due === 0;
    if (due) $('due-text').textContent = due + (due === 1 ? ' topic is' : ' topics are') + ' due for revision.';
  }

  /* ---------- render: tasks ---------- */
  function listKey() { return S.ui.taskList === 'personal' ? 'chores' : 'tasks'; }
  function renderTasks() {
    renderUpNext();
    var key = listKey(), personal = key === 'chores', arr = S[key];
    Array.prototype.forEach.call($('task-seg').children, function (b) { b.setAttribute('aria-pressed', String(b.getAttribute('data-tl') === S.ui.taskList)); });
    $('task-subject-field').hidden = personal;
    $('task-form').classList.toggle('personal', personal);
    $('task-text-label').textContent = personal ? 'New chore or errand' : 'New task';
    $('task-add').textContent = personal ? 'Add' : 'Add task';
    var list = $('task-list'); list.textContent = '';
    var open = arr.filter(function (t) { return !t.done; });
    var done = arr.filter(function (t) { return t.done; });
    $('task-count').textContent = arr.length ? open.length + ' open, ' + done.length + ' done' : '';
    $('clear-done').hidden = done.length === 0;
    if (!arr.length) { list.appendChild(el('li', { class: 'empty', text: personal ? 'Nothing here yet. Add chores, errands, anything that is not school.' : 'No tasks yet. Add the first one above.' })); return; }
    open.concat(done).forEach(function (t) {
      var box = el('input', { type: 'checkbox', id: 'task-' + t.id });
      box.checked = !!t.done;
      box.addEventListener('change', function () { t.done = !t.done; persist(); renderTasks(); if (t.done) pulse($('task-' + t.id), 'win'); });
      var subj = !personal && t.subjectId ? byId(S.subjects, t.subjectId) : null;
      var x = el('button', { type: 'button', class: 'x', title: 'Delete', 'aria-label': 'Delete ' + t.text, text: '×' });
      x.addEventListener('click', function () { removeWithUndo(function () { return S[key]; }, t, 'Task deleted.', renderTasks); });
      var kids = [el('label', {}, [box, el('span', { class: 't', text: t.text })])];
      if (subj) kids.push(el('span', { class: 'tag', text: subj.name, title: subjectLabel(subj) }));
      kids.push(x);
      list.appendChild(el('li', { class: 'row task' + (t.done ? ' done' : '') }, kids));
    });
  }

  /* ---------- render: topics ---------- */
  var editMode = false, collapsed = {}, focusKey = null;
  function isDue(t) { return t.level > 0 && (!t.revised || daysSince(t.revised) > S.settings.staleDays); }
  function needsAttention(t) { return (t.level > 0 && t.level < 3) || isDue(t); }
  function revisedText(t) {
    if (!t.revised) return 'Not revised yet';
    var d = daysSince(t.revised);
    return d <= 0 ? 'Revised today' : d === 1 ? 'Revised yesterday' : d < 14 ? 'Revised ' + d + ' days ago' : 'Revised ' + Math.floor(d / 7) + ' weeks ago';
  }
  function setLevel(t, n) {
    t.level = (t.level === n) ? n - 1 : n;
    t.revised = dkey(new Date());
    persist(); renderTopics(); renderToday();
  }
  // The Orbit desktop app calls this with Papers results: [{ code: 'B5.1', pct: 0-100 }, ...]. It only ever raises a topic's confidence.
  window.orbitPapers = function (list) {
    if (!Array.isArray(list)) return 0;
    var by = {}, changed = 0;
    list.forEach(function (r) { if (r && typeof r.code === 'string' && isFinite(r.pct)) by[r.code] = r.pct; });
    S.modules.forEach(function (m) { m.topics.forEach(function (t) {
      if (!(t.code in by)) return;
      var p = by[t.code], lvl = p >= 85 ? 4 : p >= 65 ? 3 : p >= 40 ? 2 : 1;
      if (lvl > t.level) { t.level = lvl; changed++; }
    }); });
    if (changed) { persist(); renderTopics(); renderToday(); }
    return changed;
  };
  function renderTopics() {
    renderUpNext();
    var tabs = Array.prototype.filter.call($('topic-subjects').children, function (b) { b.hidden = !picked(b.getAttribute('data-ts')); return !b.hidden; });
    if (!picked(S.ui.topicSubject)) S.ui.topicSubject = tabs.length ? tabs[0].getAttribute('data-ts') : '';
    var subj = S.ui.topicSubject, filter = S.ui.topicFilter;
    $('topic-spec').textContent = SPEC_NOTE[subj] || '';
    Array.prototype.forEach.call($('topic-subjects').children, function (b) { b.setAttribute('aria-pressed', String(b.getAttribute('data-ts') === subj)); });
    Array.prototype.forEach.call($('topic-filter').children, function (b) { b.setAttribute('aria-pressed', String(b.getAttribute('data-tf') === filter)); });
    $('topic-edit').setAttribute('aria-pressed', String(editMode));
    $('topic-edit').textContent = editMode ? 'Done editing' : 'Edit list';

    var mods = S.modules.filter(function (m) { return m.subject === subj; });
    var all = []; mods.forEach(function (m) { all = all.concat(m.topics); });
    $('tile-conf').textContent = all.filter(function (t) { return t.level >= 3; }).length + ' of ' + all.length;
    $('tile-due').textContent = all.filter(isDue).length;
    $('tile-new').textContent = all.filter(function (t) { return t.level === 0; }).length;
    var avg = all.length ? Math.round(all.reduce(function (a, t) { return a + t.level / 4; }, 0) / all.length * 100) : 0;
    $('topic-overall').textContent = all.length ? avg + '% overall' : '';

    var host = $('topic-list'); host.textContent = '';
    var shown = 0;
    mods.forEach(function (m) {
      var rows = m.topics.filter(function (t) {
        return filter === 'all' || (filter === 'attention' && needsAttention(t)) || (filter === 'new' && t.level === 0);
      });
      if (!rows.length && !editMode) return;
      shown++;
      var mavg = m.topics.length ? Math.round(m.topics.reduce(function (a, t) { return a + t.level / 4; }, 0) / m.topics.length * 100) : 0;
      var det = el('details', { class: 'block mod' });
      if (!collapsed[m.id]) det.setAttribute('open', '');
      det.addEventListener('toggle', function () { collapsed[m.id] = !det.open; });
      var bar = el('div', { class: 'bar', role: 'img', 'aria-label': mavg + ' percent' }, [fillBar(el('i', { style: 'width:' + mavg + '%' }))]);
      det.appendChild(el('summary', {}, [
        el('span', { class: 'code', text: m.code }),
        el('span', { class: 'm-title', text: m.title }),
        bar,
        el('span', { class: 'pct', text: mavg + '%' }),
        el('span', { class: 'chev', 'aria-hidden': 'true' })
      ]));
      var body = el('div', { class: 'mod-body' });
      rows.forEach(function (t) {
        var ctl = el('div', { class: 'dots-ctl', role: 'group', 'aria-label': 'Confidence for ' + t.code });
        [1, 2, 3, 4].forEach(function (n) {
          var b = el('button', { type: 'button', class: 'dot-btn', 'aria-pressed': String(t.level >= n), title: LEVELS[n], 'aria-label': t.code + ': ' + LEVELS[n], 'data-key': t.id + '-' + n }, [el('i')]);
          b.addEventListener('click', function () { focusKey = t.id + '-' + n; setLevel(t, n); });
          ctl.appendChild(b);
        });
        var due = isDue(t), isToday = t.revised === dkey(new Date());
        var rev = el('span', { class: 'rev' });
        rev.appendChild(document.createTextNode(revisedText(t)));
        if (due) { rev.appendChild(document.createTextNode(' · ')); rev.appendChild(el('b', { text: 'Due' })); }
        var revBtn = el('button', { type: 'button', class: 'btn plain rbtn', text: isToday ? 'Revised' : 'Mark revised', 'data-key': t.id + '-r' });
        revBtn.disabled = isToday;
        revBtn.addEventListener('click', function () { t.revised = dkey(new Date()); persist(); renderTopics(); renderToday(); });
        var row = el('div', { class: 'trow' + (editMode ? ' editing' : '') }, [
          el('span', { class: 'tcode', text: t.code }),
          el('span', { class: 'ttitle', text: t.title }),
          ctl,
          el('span', { class: 'lvl', text: LEVELS[t.level] }),
          rev,
          revBtn
        ]);
        if (editMode) {
          var del = el('button', { type: 'button', class: 'x', title: 'Remove topic', 'aria-label': 'Remove ' + t.code, text: '×' });
          del.addEventListener('click', function () {
            removeWithUndo(function () { return m.topics; }, t, 'Topic removed.', function () { renderTopics(); renderToday(); });
          });
          row.appendChild(del);
        }
        body.appendChild(row);
      });
      if (editMode) {
        var uc = 'add-code-' + m.id, ut = 'add-title-' + m.id;
        var code = el('input', { type: 'text', id: uc, maxlength: '12', placeholder: m.code + '.x' });
        var title = el('input', { type: 'text', id: ut, maxlength: '120' });
        var add = el('button', { type: 'button', class: 'btn', text: 'Add topic' });
        add.addEventListener('click', function () {
          var tt = title.value.trim(); if (!tt) return;
          m.topics.push({ id: uid(), code: code.value.trim() || m.code, title: tt, level: 0, revised: null });
          persist(); renderTopics();
        });
        body.appendChild(el('div', { class: 'addtopic' }, [
          el('div', { class: 'field' }, [el('label', { class: 'label', for: uc, text: 'Code' }), code]),
          el('div', { class: 'field' }, [el('label', { class: 'label', for: ut, text: 'New topic in ' + m.code }), title]),
          add
        ]));
      }
      det.appendChild(body);
      host.appendChild(det);
    });
    if (!shown) {
      host.appendChild(el('p', { class: 'empty', text: filter === 'attention' ? 'Nothing needs attention right now.' : filter === 'new' ? 'Every topic here has been started.' : 'No topics in this subject. Turn on Edit list to add some.' }));
    }
    if (focusKey) {
      var f = host.querySelector('[data-key="' + focusKey + '"]');
      if (f && !f.disabled) f.focus();
      focusKey = null;
    }
  }

  /* ---------- render: stats ---------- */
  /* ---------- render: grades (one tab per subject) ---------- */
  var GRADE_KINDS = ['Mock', 'Past paper', 'Test'];
  var GRADE_TILE = 10, GRADE_GAP = 3, gradeEdit = null;   // gradeEdit: id of the result being edited
  function gradeText(g) { return g === 0 ? 'U' : String(g); }           // 0 is stored for U
  function gradesFor(id) {
    return S.grades.filter(function (g) { return g.subjectId === id; }).sort(function (a, b) {
      return a.date < b.date ? -1 : a.date > b.date ? 1 : (a.id < b.id ? -1 : 1);
    });
  }
  function targetOf(id) { var t = Number(S.targets[id]); return t >= 1 && t <= 9 ? t : 0; }
  function gradeSummary(id) {
    var list = gradesFor(id), n = list.length;
    if (!n) return { n: 0, list: list };
    var latest = list[n - 1], prev = n > 1 ? list[n - 2] : null, sum = 0, best = 0;
    list.forEach(function (x) { sum += x.grade; if (x.grade > best) best = x.grade; });
    return { n: n, list: list, latest: latest.grade, delta: prev ? latest.grade - prev.grade : null, avg: sum / n, best: best };
  }
  function shortDate(key) { return parseKey(key).toLocaleDateString(undefined, { day: 'numeric', month: 'short' }); }
  function gradeLine(x) {
    return [x.kind, shortDate(x.date), x.marks !== null && x.outOf ? x.marks + '/' + x.outOf + ' marks' : ''].filter(Boolean).join(' · ');
  }

  function renderGrades() {
    var cur = S.ui.gradeSubject, subj = cur !== 'all' ? byId(S.subjects, cur) : null;
    if (cur !== 'all' && !subj) cur = S.ui.gradeSubject = 'all';        // that subject was removed
    var tabs = $('g-tabs'); tabs.textContent = '';
    function tab(id, label, colour) {
      var b = el('button', { type: 'button', class: 'tab', 'aria-pressed': String(cur === id) }, colour ? [el('i', { class: 'sdot', style: '--c:' + colour }), label] : [label]);
      b.addEventListener('click', function () { S.ui.gradeSubject = id; persist(); renderGrades(); });
      tabs.appendChild(b);
    }
    tab('all', 'Overview');
    S.subjects.forEach(function (s) { tab(s.id, s.name, subjectColour(s)); });
    var body = $('g-body'); body.textContent = '';
    if (subj) renderGradeSubject(body, subj); else renderGradeOverview(body);
  }

  function renderGradeOverview(body) {
    var ul = el('ul');
    S.subjects.forEach(function (s) {
      var m = gradeSummary(s.id), t = targetOf(s.id), parts = [];
      parts.push(m.n ? m.n + (m.n === 1 ? ' result' : ' results') : 'No results yet');
      if (t) parts.push('target ' + t);
      if (m.n && t) parts.push(m.latest >= t ? 'on target' : (t - m.latest) + ' below');
      var spark = el('span', { class: 'g-spark', style: '--c:' + subjectColour(s), 'aria-hidden': 'true' },
        m.list.slice(-6).map(function (x) { return el('i', { style: '--h:' + (x.grade / 9 * 100) + '%' }); }));
      var open = el('button', { type: 'button', 'aria-label': s.name + ': open grades' }, [
        el('i', { class: 'sdot', style: '--c:' + subjectColour(s) }),
        el('span', { class: 'grow' }, [subjectLabel(s), el('span', { class: 'sec', text: parts.join(' · ') })]),
        spark,
        el('span', { class: 'g-big', text: m.n ? gradeText(m.latest) : '–' })
      ]);
      open.addEventListener('click', function () { S.ui.gradeSubject = s.id; persist(); renderGrades(); });
      ul.appendChild(el('li', { class: 'row g-row' }, [open]));
    });
    body.appendChild(el('div', { class: 'block' }, [ul]));
    if (!S.grades.length) body.appendChild(el('p', { class: 'note', style: 'margin-top:var(--s-3)', text: 'Open a subject tab and add your first mock, past paper or test result.' }));
  }

  function renderGradeSubject(body, s) {
    var m = gradeSummary(s.id), t = targetOf(s.id), colour = subjectColour(s);

    /* summary and target */
    var sel = el('select', { id: 'g-target', 'aria-label': 'Target grade' }, [el('option', { value: '', text: 'No target' })].concat(
      [9, 8, 7, 6, 5, 4, 3].map(function (g) { return el('option', { value: String(g), text: 'Grade ' + g }); })));
    sel.value = t ? String(t) : '';
    sel.addEventListener('change', function () {
      if (sel.value) S.targets[s.id] = Number(sel.value); else delete S.targets[s.id];
      persist(); renderGrades();
    });
    var latestNote = m.n ? (m.delta === null ? 'first result' : m.delta > 0 ? '+' + m.delta + ' since last' : m.delta < 0 ? m.delta + ' since last' : 'same as last') : '';
    body.appendChild(el('div', { class: 'block pad' }, [el('div', { class: 'trio', style: 'margin-top:0' }, [
      el('div', {}, [el('span', { class: 'stat-sm', text: m.n ? gradeText(m.latest) : '–' }), el('span', { class: 'label', text: latestNote ? 'Latest · ' + latestNote : 'Latest' })]),
      el('div', {}, [el('span', { class: 'stat-sm', text: m.n ? m.avg.toFixed(1) : '–' }), el('span', { class: 'label', text: m.n ? 'Average · best ' + gradeText(m.best) : 'Average' })]),
      el('div', {}, [sel, el('span', { class: 'label', text: t && m.n ? (m.latest >= t ? 'Latest is on target' : (t - m.latest) + ' grade' + (t - m.latest === 1 ? '' : 's') + ' to go') : 'Target grade' })])
    ])]));

    /* add or edit a result */
    var editing = gradeEdit && S.grades.find(function (x) { return x.id === gradeEdit && x.subjectId === s.id; });
    if (!editing) gradeEdit = null;
    function field(label, input) { return el('div', { class: 'field' }, [el('label', { class: 'label', for: input.id, text: label }), input]); }
    var kinds = GRADE_KINDS.slice();
    S.grades.forEach(function (x) { if (x.kind && kinds.indexOf(x.kind) < 0) kinds.push(x.kind); });
    var kind = el('input', { type: 'text', id: 'g-kind', list: 'g-kinds', maxlength: '30', autocomplete: 'off', placeholder: 'Mock, Test, End of topic' });
    var kindList = el('datalist', { id: 'g-kinds' }, kinds.map(function (k) { return el('option', { value: k }); }));
    var gradeIn = el('input', { type: 'text', id: 'g-grade', maxlength: '1', autocomplete: 'off', placeholder: '1–9 or U', style: 'text-transform:uppercase' });
    var date = el('input', { type: 'date', id: 'g-date', max: dkey(new Date()) }); date.value = dkey(new Date());
    var title = el('input', { type: 'text', id: 'g-title', maxlength: '60', autocomplete: 'off', placeholder: 'Paper 1, June 2023' });
    var marks = el('input', { type: 'number', id: 'g-marks', min: '0', step: 'any' }), outOf = el('input', { type: 'number', id: 'g-out', min: '1', step: 'any' });
    if (editing) {
      kind.value = editing.kind || ''; gradeIn.value = gradeText(editing.grade); date.value = editing.date; title.value = editing.title || '';
      marks.value = editing.marks === null || editing.marks === undefined ? '' : editing.marks; outOf.value = editing.outOf || '';
    }
    var cancel = el('button', { type: 'button', class: 'btn', text: 'Cancel' });
    cancel.addEventListener('click', function () { gradeEdit = null; renderGrades(); });
    var form = el('form', { class: 'g-form' }, [
      field('Grade', gradeIn), field('Type', kind), kindList, field('Date', date),
      field('Name (optional)', title), field('Marks', marks), field('Out of', outOf),
      el('button', { type: 'submit', class: 'btn primary', text: editing ? 'Save changes' : 'Add result' })
    ].concat(editing ? [cancel] : []));
    form.addEventListener('submit', function (e) {
      e.preventDefault();
      var gv = gradeIn.value.trim().toUpperCase();
      if (!/^[1-9U]$/.test(gv)) { toast('Type a grade from 1 to 9, or U.'); pulse(gradeIn, 'nope'); gradeIn.focus(); return; }
      var mk = marks.value === '' ? null : Number(marks.value), ot = outOf.value === '' ? null : Number(outOf.value);
      if ((mk === null) !== (ot === null)) { toast('Fill in both marks and out of, or leave both empty.'); pulse(mk === null ? marks : outOf, 'nope'); return; }
      if (mk !== null && !(ot > 0 && mk >= 0 && mk <= ot)) { toast('Marks must be between 0 and the total.'); pulse(marks, 'nope'); return; }
      var rec = { kind: kind.value.trim() || 'Test', title: title.value.trim(), date: date.value || dkey(new Date()), grade: gv === 'U' ? 0 : Number(gv), marks: mk, outOf: ot };
      if (editing) Object.assign(editing, rec); else S.grades.push(Object.assign({ id: uid(), subjectId: s.id }, rec));
      gradeEdit = null;
      persist(); renderGrades(); toast(editing ? 'Result updated.' : 'Result added.');
    });
    body.appendChild(el('h2', { style: 'margin-top:var(--s-5)', text: editing ? 'Edit result' : 'Add a result' }));
    body.appendChild(el('div', { class: 'block pad' }, [form]));
    if (editing) setTimeout(function () { gradeIn.focus(); }, 0);

    /* chart: one column of 9 tiles per result, latest 12 */
    if (m.n) {
      var shown = m.list.slice(-12), chart = el('div', { class: 'g-chart', style: '--c:' + colour });
      shown.forEach(function (x) {
        var stack = el('div', { class: 'g-stack' });
        for (var k = 9; k >= 1; k--) stack.appendChild(el('i', { class: (k <= x.grade ? 'on' : '') + (k === t ? ' tgt' : '') }));
        var label = (x.title || x.kind) + ' · ' + gradeLine(x) + ' · grade ' + gradeText(x.grade);
        chart.appendChild(el('div', { class: 'g-col', title: label, role: 'img', 'aria-label': label }, [
          el('span', { class: 'g-val', text: gradeText(x.grade) }), stack, el('span', { class: 'g-date', text: shortDate(x.date) })]));
      });
      body.appendChild(el('div', { class: 'block pad', style: 'margin-top:var(--s-4)' }, [chart,
        el('p', { class: 'note', style: 'margin-top:var(--s-3)', text: (t ? 'Dashed tile: your target, grade ' + t + '. ' : '') + (m.n > 12 ? 'Showing the latest 12 of ' + m.n + '.' : '') })]));
    }

    /* history, newest first */
    if (m.n) {
      var ul = el('ul');
      m.list.slice().reverse().forEach(function (x) {
        var del = el('button', { type: 'button', class: 'x', title: 'Delete', 'aria-label': 'Delete result', text: '×' });
        del.addEventListener('click', function () { removeWithUndo(function () { return S.grades; }, x, 'Result deleted.', renderGrades); });
        var edit = el('button', { type: 'button', class: 'x', title: 'Edit', 'aria-label': 'Edit result', text: '✎' });
        edit.addEventListener('click', function () { gradeEdit = x.id; renderGrades(); });
        ul.appendChild(el('li', { class: 'row' }, [
          el('span', { class: 'g-badge', text: gradeText(x.grade) }),
          el('span', { class: 'grow' }, [x.title || x.kind, el('span', { class: 'sec', text: gradeLine(x) })]), edit, del]));
      });
      body.appendChild(el('h2', { style: 'margin-top:var(--s-5)', text: 'History' }));
      body.appendChild(el('div', { class: 'block' }, [ul]));
    }
  }

  var ui = { day: dkey(new Date()) };
  function rowBars(container, entries, emptyText) {
    container.textContent = '';
    if (!entries.length) { container.appendChild(el('p', { class: 'note', text: emptyText })); return; }
    var max = entries[0].sec;
    entries.forEach(function (e) {
      var i = fillBar(el('i', { style: 'width:' + Math.max(3, Math.round(e.sec / max * 100)) + '%' }));
      container.appendChild(el('div', { class: 'rowbar', style: '--c:' + e.colour }, [
        el('div', { class: 'top-line' }, [el('span', { class: 'name', text: e.name }), el('span', { class: 'time', text: fmtDur(e.sec) })]),
        el('div', { class: 'bar' }, [i])
      ]));
    });
  }
  function renderStats() {
    var sel = parseKey(ui.day), ws = mondayOf(sel), todayKey = dkey(new Date());
    var keys = [], totals = [], i;
    for (i = 0; i < 7; i++) keys.push(dkey(addDays(ws, i)));
    var inWeek = {}; keys.forEach(function (k) { inWeek[k] = []; });
    S.sessions.forEach(function (s) { var k = sessionDay(s); if (inWeek[k]) inWeek[k].push(s); });
    keys.forEach(function (k) { totals.push(sumSeconds(inWeek[k])); });
    var weekTotal = totals.reduce(function (a, b) { return a + b; }, 0);
    var max = Math.max.apply(null, totals.concat([3600]));

    var opts = { day: 'numeric', month: 'short' };
    $('wk-range').textContent = ws.toLocaleDateString(undefined, opts) + ' to ' + addDays(ws, 6).toLocaleDateString(undefined, opts);
    $('wk-next').disabled = dkey(addDays(ws, 7)) > todayKey;

    var bars = $('bars'); bars.textContent = '';
    keys.forEach(function (k, idx) {
      var pct = totals[idx] > 0 ? Math.max(3, Math.round(totals[idx] / max * 100)) : 0;
      var d = parseKey(k);
      var b = el('button', {
        type: 'button', class: 'bar-col' + (k === todayKey ? ' today' : ''), 'aria-pressed': String(k === ui.day),
        'aria-label': DAY_NAMES[idx] + ' ' + d.getDate() + ': ' + (totals[idx] ? fmtDur(totals[idx]) : 'no study')
      }, [
        el('span', { class: 'bar-val', text: fmtCompact(totals[idx]) }),
        el('span', { class: 'bar-track' }, [fillBar(el('i', { class: 'bar-fill', style: 'height:' + pct + '%' }))]),
        el('span', { class: 'bar-day', text: DAY_NAMES[idx] }),
        el('span', { class: 'bar-date', text: String(d.getDate()) })
      ]);
      b.addEventListener('click', function () { ui.day = k; renderStats(); });
      bars.appendChild(b);
    });

    var selSessions = inWeek[ui.day] || [];
    $('s-day-label').textContent = ui.day === todayKey ? 'Today' : parseKey(ui.day).toLocaleDateString(undefined, { weekday: 'long' });
    $('s-day').textContent = fmtDur(sumSeconds(selSessions));
    $('s-week').textContent = fmtDur(weekTotal);
    var elapsedDays = keys.filter(function (k) { return k <= todayKey; }).length;
    $('s-avg').textContent = fmtDur(elapsedDays ? Math.round(weekTotal / elapsedDays) : 0);

    var subj = {}, act = {};
    keys.forEach(function (k) {
      inWeek[k].forEach(function (s) {
        var sj = byId(S.subjects, s.subjectId), ac = byId(S.activities, s.activityId);
        var sn = sj ? subjectLabel(sj) : 'Removed subject', an = ac ? ac.name : 'Removed activity';
        subj[sn] = subj[sn] || { name: sn, sec: 0, colour: subjectColour(sj) }; subj[sn].sec += s.seconds;
        act[an] = act[an] || { name: an, sec: 0, colour: 'var(--accent)' }; act[an].sec += s.seconds;
      });
    });
    function toList(o) { return Object.keys(o).map(function (n) { return o[n]; }).sort(function (a, b) { return b.sec - a.sec; }); }
    rowBars($('by-subject'), toList(subj), 'No study logged this week.');
    rowBars($('by-activity'), toList(act), 'No study logged this week.');

    $('log-title').textContent = 'Sessions on ' + parseKey(ui.day).toLocaleDateString(undefined, { weekday: 'long', day: 'numeric', month: 'long' });
    var sl = $('session-list'); sl.textContent = '';
    if (!selSessions.length) sl.appendChild(el('li', { class: 'empty', text: 'No sessions on this day.' }));
    selSessions.slice().sort(function (a, b) { return a.at < b.at ? 1 : -1; }).forEach(function (s) {
      var sj = byId(S.subjects, s.subjectId), ac = byId(S.activities, s.activityId), when = new Date(s.at);
      var del = el('button', { type: 'button', class: 'x', title: 'Delete session', 'aria-label': 'Delete session', text: '×' });
      del.addEventListener('click', function () { removeWithUndo(function () { return S.sessions; }, s, 'Session deleted.', renderAll); });
      sl.appendChild(el('li', { class: 'row' }, [
        el('i', { class: 'sdot', style: '--c:' + subjectColour(sj) }),
        el('span', { class: 'grow' }, [sj ? sj.name : 'Removed subject', el('span', { class: 'sec', text: (ac ? ac.name : 'Removed activity') + ' · ' + pad(when.getHours()) + ':' + pad(when.getMinutes()) })]),
        el('span', { class: 'val', text: fmtDur(s.seconds) }),
        del
      ]));
    });
    var md = $('m-date'); md.max = todayKey; if (!md.value) md.value = ui.day;
  }

  /* ---------- render: settings ---------- */
  function boardSelect(value, label) {
    var s = el('select', { 'aria-label': label });
    BOARDS.forEach(function (b) { s.appendChild(el('option', { value: b, text: b || 'No exam board' })); });
    s.value = value || '';
    return s;
  }
  function afterListChange() { fillSelects(); renderAll(); renderSettings(); }
  function renderSettings() {
    var sl = $('sub-list'); sl.textContent = '';
    if (!S.subjects.length) sl.appendChild(el('p', { class: 'empty', text: 'No subjects yet.' }));
    S.subjects.forEach(function (s) {
      var name = el('input', { type: 'text', maxlength: '60', 'aria-label': 'Subject name', value: s.name });
      name.addEventListener('change', function () {
        var v = name.value.trim();
        if (!v) { name.value = s.name; return; }
        s.name = v; persist(); fillSelects(); renderAll();
      });
      var board = boardSelect(s.board, 'Exam board for ' + s.name);
      board.addEventListener('change', function () { s.board = board.value; persist(); fillSelects(); renderAll(); });
      var del = el('button', { type: 'button', class: 'x', title: 'Remove subject', 'aria-label': 'Remove ' + s.name, text: '×' });
      del.addEventListener('click', function () { removeWithUndo(function () { return S.subjects; }, s, s.name + ' removed.', afterListChange); });
      sl.appendChild(el('div', { class: 'row sub-row' }, [el('i', { class: 'sdot', style: '--c:' + subjectColour(s) }), name, board, del]));
    });
    var al = $('act-list'); al.textContent = '';
    S.activities.forEach(function (a) {
      var del = el('button', { type: 'button', class: 'x', title: 'Remove activity', 'aria-label': 'Remove ' + a.name, text: '×' });
      del.addEventListener('click', function () { removeWithUndo(function () { return S.activities; }, a, a.name + ' removed.', afterListChange); });
      al.appendChild(el('span', { class: 'act' }, [el('span', { text: a.name }), del]));
    });
    $('p-focus').value = S.settings.focus; $('p-short').value = S.settings.short;
    $('p-long').value = S.settings.long; $('p-every').value = S.settings.every;
    $('p-stale').value = S.settings.staleDays; $('p-goal').value = S.settings.goalMinutes;
    Array.prototype.forEach.call($('theme-seg').children, function (b) { b.setAttribute('aria-pressed', String(b.getAttribute('data-th') === S.ui.theme)); });
    Array.prototype.forEach.call($('look-seg').children, function (b) { b.setAttribute('aria-pressed', String(b.getAttribute('data-lk') === S.ui.look)); });
    $('critter-pick').value = S.ui.animals;
    Array.prototype.forEach.call($('pal-seg').children, function (b) { b.setAttribute('aria-pressed', String(b.getAttribute('data-pal') === S.ui.palette)); });
  }

  /* ---------- theme, sidebar, views ---------- */
  var PALETTES = [['night', 'Night', '#6E9BFF'], ['sakura', 'Sakura', '#FF8FB8'], ['mint', 'Mint', '#2ED6A0'], ['ember', 'Ember', '#FFA14A']];
  function applyTheme() {
    var t = S.ui.theme;
    if (t === 'light' || t === 'dark') document.documentElement.setAttribute('data-theme', t);
    else document.documentElement.removeAttribute('data-theme');
    var p = S.ui.palette, known = PALETTES.some(function (x) { return x[0] === p; });
    if (known && p !== 'night') document.documentElement.setAttribute('data-palette', p); else document.documentElement.removeAttribute('data-palette');
    if (isMin()) document.documentElement.setAttribute('data-look', 'minimal'); else document.documentElement.removeAttribute('data-look');
    if (['book', 'studio', 'ascii', 'aero', 'chrome', 'swiss'].indexOf(S.ui.look) >= 0) document.documentElement.setAttribute('data-skin', S.ui.look); else document.documentElement.removeAttribute('data-skin');   // Exercise Book and Studio sit on top of Minimal
  }
  function isMin() { return ['minimal', 'book', 'studio', 'ascii', 'aero', 'chrome', 'swiss'].indexOf(S.ui.look) >= 0; }   // Minimal look: no pixel art, no animal background
  // Background animals run in a separate page (ascii-animals.html) shown behind the app.
  function applyCritters() {
    var k = S.ui.animals, f = $('critters');
    if (isMin()) { f.hidden = true; f.removeAttribute('src'); return; }
    f.hidden = k === 'off';
    if (k !== 'off') f.src = 'ascii-animals.html?bg#' + k;
  }
  function buildRing() {
    var g = $('tiles'), ns = 'http://www.w3.org/2000/svg';
    for (var i = 0; i < TILES; i++) {
      var a = i / TILES * Math.PI * 2 - Math.PI / 2, r = document.createElementNS(ns, 'rect');
      r.setAttribute('x', -6); r.setAttribute('y', -6); r.setAttribute('width', 12); r.setAttribute('height', 12);
      r.setAttribute('transform', 'translate(' + (150 + Math.cos(a) * 132).toFixed(1) + ' ' + (150 + Math.sin(a) * 132).toFixed(1) + ') rotate(' + (a * 180 / Math.PI).toFixed(1) + ')');
      g.appendChild(r);
    }
  }
  function applySidebar() {
    var c = S.ui.collapsed === '1';
    $('app').classList.toggle('collapsed', c);
    $('collapse').setAttribute('aria-label', c ? 'Expand sidebar' : 'Collapse sidebar');
    $('collapse').title = c ? 'Expand sidebar' : 'Collapse sidebar';
  }
  function setView(v) {
    if (VIEWS.indexOf(v) < 0) v = 'study';
    S.ui.view = v;
    VIEWS.forEach(function (n) { $('view-' + n).hidden = n !== v; });
    Array.prototype.forEach.call(document.querySelectorAll('.nav-item'), function (b) {
      if (b.getAttribute('data-view') === v) b.setAttribute('aria-current', 'page'); else b.removeAttribute('aria-current');
    });
    if (v === 'stats') renderStats();
    if (v === 'topics') renderTopics();
    if (v === 'plan') renderPlan();
    if (v === 'orbit') renderOrbit();
    if (v === 'grades') renderGrades();
    if (v === 'settings') renderSettings();
    if (v === 'study') renderToday();
    if (v === 'games') window.orbitGames.show(); else window.orbitGames.hide();
    updateClock();
    persist();
    window.scrollTo(0, 0);
  }
  /* ---------- plan: a weekly revision timetable, a builder that fills your free time, and spaced-repetition suggestions ---------- */
  var DAYS = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'];
  var REVIEW_GAP = [0, 2, 4, 7, 14]; // days before a topic of that confidence level is worth revising again
  var PPM = 1.3, GAP = 24;           // timetable: pixels per minute, and the height of a folded run of empty hours
  var BLOCKS = [20, 25, 30, 40, 45, 50, 60, 75, 90], BREAKS = [0, 5, 10, 15, 20, 30];
  function weekKey() { return dkey(mondayOf(new Date())); }
  function todayIdx() { return (new Date().getDay() + 6) % 7; }
  function hhmm(m) { return pad(Math.floor(m / 60)) + ':' + pad(m % 60); }
  function nowMins() { var d = new Date(); return d.getHours() * 60 + d.getMinutes(); }
  function timed(p) { return typeof p.start === 'number' && p.start >= 0 && p.start < 1440; }
  function slotEnd(p) { return p.start + p.mins; }
  function clampMins(v) { return Math.max(5, Math.min(240, Math.round(Number(v)) || 30)); }
  function slotName(p) { var sj = byId(S.subjects, p.subjectId); return sj ? sj.name : (p.text || 'Revision'); }
  function startVal(sel) { return sel.value === '' ? null : Number(sel.value); }
  // Times every `step` minutes. A value off that grid (a built block at 17:55) still gets its own option.
  function fillTimes(sel, from, to, step, val, anyLabel) {
    var ms = [];
    for (var m = from; m <= to; m += step) ms.push(m);
    if (typeof val === 'number' && ms.indexOf(val) < 0) { ms.push(val); ms.sort(function (a, b) { return a - b; }); }
    sel.textContent = '';
    if (anyLabel) sel.appendChild(el('option', { value: '', text: anyLabel }));
    ms.forEach(function (x) { sel.appendChild(el('option', { value: String(x), text: hhmm(x) })); });
    sel.value = typeof val === 'number' ? String(val) : '';
  }
  function fillNums(sel, list, val) {
    if (list.indexOf(val) < 0) list = list.concat([val]).sort(function (a, b) { return a - b; });
    sel.textContent = '';
    list.forEach(function (n) { sel.appendChild(el('option', { value: String(n), text: n ? n + ' min' : 'None' })); });
    sel.value = String(val);
  }
  function fillDays(sel, val) {
    if (!sel.options.length) DAYS.forEach(function (n, i) { sel.appendChild(el('option', { value: String(i), text: n })); });
    sel.value = String(val);
  }
  function fillPlanSubjects(sel, val) {
    sel.textContent = '';
    sel.appendChild(el('option', { value: '', text: 'Any subject' }));
    S.subjects.forEach(function (s) { sel.appendChild(el('option', { value: s.id, text: subjectLabel(s) })); });
    sel.value = byId(S.subjects, val) ? val : '';
  }
  function planSuggestions() {
    var out = [];
    myMods().forEach(function (m) { m.topics.forEach(function (t) {
      if (t.level < 1) return;
      var age = t.revised ? daysSince(t.revised) : 999, over = age - REVIEW_GAP[Math.min(t.level, 4)];
      var planned = S.plan.some(function (p) { return p.topicId === t.id; });
      if (over >= 0 && !planned) out.push({ t: t, m: m, over: over });
    }); });
    out.sort(function (a, b) { return a.t.level - b.t.level || b.over - a.over; });
    return out.slice(0, 5);
  }
  function afterPlan() { renderPlan(); renderUpNext(); }
  function addSlot(day, subjectId, text, mins, topicId, start) {
    var p = { id: uid(), day: day, subjectId: subjectId || '', text: text, mins: mins, topicId: topicId || '', doneWeek: '' };
    if (typeof start === 'number') p.start = start;
    S.plan.push(p);
    persist(); afterPlan();
  }
  // The block running now, or the next one still to come today (for Up next).
  function ttNext() {
    var d = todayIdx(), now = nowMins(), wk = weekKey();
    var list = S.plan.filter(function (p) { return p.day === d && timed(p) && p.doneWeek !== wk && slotEnd(p) > now; });
    list.sort(function (a, b) { return a.start - b.start; });
    return list.length ? { p: list[0], live: list[0].start <= now } : null;
  }

  /* builder */
  function ttDayOn(i) { return (S.settings.ttDays >> i) & 1; }
  function ttSkip() { return S.ui.ttSkip ? S.ui.ttSkip.split(',') : []; }
  function ttSubjects() { var skip = ttSkip(); return S.subjects.filter(function (s) { return skip.indexOf(s.id) < 0; }); }
  // Block start times inside each chosen day's free time, stepping round any slot you added yourself.
  function ttFreeSlots() {
    var st = S.settings, out = [];
    for (var d = 0; d < 7; d++) {
      if (!ttDayOn(d)) continue;
      var day = d, t = d < 5 ? st.ttWdFrom : st.ttWeFrom, to = d < 5 ? st.ttWdTo : st.ttWeTo;
      var mine = S.plan.filter(function (p) { return !p.gen && p.day === day && timed(p); });
      while (t + st.ttBlock <= to) {
        var clash = 0, at = t;
        mine.forEach(function (p) { if (p.start < at + st.ttBlock && slotEnd(p) > at) clash = Math.max(clash, slotEnd(p)); });
        if (clash) { t = clash + st.ttBreak; continue; }
        out.push({ day: d, start: t });
        t += st.ttBlock + st.ttBreak;
      }
    }
    return out;
  }
  function subjectTopics(s) {
    var out = [];
    S.modules.forEach(function (m) { if (m.subject.toLowerCase() === s.name.toLowerCase()) out = out.concat(m.topics); });
    return out;
  }
  // A share of 1 when every rated topic is Nailed it, 2 for Confident, 3 for Getting there, 4 for Shaky.
  // A subject with nothing rated counts as Confident.
  function ttWeight(s) {
    var sum = 0, n = 0;
    subjectTopics(s).forEach(function (t) { if (t.level > 0) { sum += t.level; n++; } });
    return n ? 5 - sum / n : 2;
  }
  // Rated topics, weakest first, then the longest overdue (the same order as the suggestions).
  function ttTopicQueue(s) {
    return subjectTopics(s).filter(function (t) { return t.level > 0; }).map(function (t) {
      return { t: t, over: (t.revised ? daysSince(t.revised) : 999) - REVIEW_GAP[Math.min(t.level, 4)] };
    }).sort(function (a, b) { return a.t.level - b.t.level || b.over - a.over; }).map(function (r) { return r.t; });
  }
  function ttBuild() {
    var subs = ttSubjects();
    if (!subs.length) { toast('Pick at least one subject.'); pulse($('tt-subjects'), 'nope'); return; }
    var before = S.plan.slice();
    S.plan = S.plan.filter(function (p) { return !p.gen; });
    var slots = ttFreeSlots();
    if (!slots.length) { S.plan = before; toast('There is no room for a block. Widen the times or shorten the blocks.'); return; }
    var w = subs.map(ttWeight), tot = w.reduce(function (a, b) { return a + b; }, 0);
    var want = w.map(function (x) { return slots.length * x / tot; }), got = subs.map(function () { return 0; });
    var queues = subs.map(ttTopicQueue), taken = {}, day = -1, onDay = {}, prev = -1;
    S.plan.forEach(function (p) { if (p.topicId) taken[p.topicId] = 1; });
    // Each block goes to the subject furthest behind its share, avoiding a repeat on the same day and back-to-back blocks.
    slots.forEach(function (sl) {
      if (sl.day !== day) { day = sl.day; onDay = {}; }
      var best = 0, top = -Infinity;
      subs.forEach(function (s, i) {
        var score = want[i] - got[i] - 100 * (onDay[i] || 0) - (i === prev ? 50 : 0);
        if (score > top) { top = score; best = i; }
      });
      got[best]++; onDay[best] = (onDay[best] || 0) + 1; prev = best;
      var q = queues[best], t = null;
      while (q.length && !t) { t = q.shift(); if (taken[t.id]) t = null; }
      if (t) taken[t.id] = 1;
      S.plan.push({ id: uid(), day: sl.day, start: sl.start, mins: S.settings.ttBlock, subjectId: subs[best].id, text: t ? t.code + ' ' + t.title : '', topicId: t ? t.id : '', doneWeek: '', gen: 1 });
    });
    S.ui.planView = 'grid'; $('tt-build').open = false;
    persist(); afterPlan();
    toast('Timetable built: ' + slots.length + ' blocks, ' + fmtDur(slots.length * S.settings.ttBlock * 60) + ' a week.', function () { S.plan = before; persist(); afterPlan(); });
  }
  var TT_TIMES = [['tt-wd-from', 'ttWdFrom', 0], ['tt-wd-to', 'ttWdTo', 1], ['tt-we-from', 'ttWeFrom', 0], ['tt-we-to', 'ttWeTo', 1]];
  function renderBuild() {
    var st = S.settings;
    TT_TIMES.forEach(function (r) { fillTimes($(r[0]), r[2] ? 390 : 360, r[2] ? 1440 : 1410, 30, st[r[1]]); });
    fillNums($('tt-block'), BLOCKS, st.ttBlock);
    fillNums($('tt-break'), BREAKS, st.ttBreak);
    var days = $('tt-days'); days.textContent = '';
    DAY_NAMES.forEach(function (n, i) {
      var b = el('button', { type: 'button', 'aria-pressed': String(!!ttDayOn(i)), text: n });
      b.addEventListener('click', function () { S.settings.ttDays ^= 1 << i; b.setAttribute('aria-pressed', String(!!ttDayOn(i))); persist(); ttPreview(); });
      days.appendChild(b);
    });
    var subs = $('tt-subjects'); subs.textContent = '';
    S.subjects.forEach(function (s) {
      var b = el('button', { type: 'button', 'aria-pressed': String(ttSkip().indexOf(s.id) < 0), text: s.name, title: subjectLabel(s) });
      b.addEventListener('click', function () {
        var on = b.getAttribute('aria-pressed') === 'true';
        var k = ttSkip().filter(function (id) { return id !== s.id && byId(S.subjects, id); });
        if (on) k.push(s.id);
        S.ui.ttSkip = k.join(','); b.setAttribute('aria-pressed', String(!on)); persist(); ttPreview();
      });
      subs.appendChild(b);
    });
    if (!S.subjects.length) subs.appendChild(el('span', { class: 'note', text: 'No subjects. Add one in Settings.' }));
    $('tt-clear').hidden = !S.plan.some(function (p) { return p.gen; });
    ttPreview();
  }
  function ttPreview() {
    var n = ttFreeSlots().length, k = ttSubjects().length;
    $('tt-preview').textContent = !k ? 'Pick at least one subject.' : n ? n + (n === 1 ? ' block' : ' blocks') + ' \u00b7 ' + fmtDur(n * S.settings.ttBlock * 60) + ' a week' : 'No room for a block with these times.';
    $('tt-go').disabled = !n || !k;
  }
  TT_TIMES.concat([['tt-block', 'ttBlock'], ['tt-break', 'ttBreak']]).forEach(function (r) {
    $(r[0]).addEventListener('change', function () { S.settings[r[1]] = Number($(r[0]).value); persist(); ttPreview(); });
  });
  $('tt-go').addEventListener('click', function () {
    var n = S.plan.filter(function (p) { return p.gen; }).length;
    if (!n) { ttBuild(); return; }
    confirmSheet('Rebuild your timetable?', 'This replaces the ' + n + (n === 1 ? ' block' : ' blocks') + ' the builder made last time, ticks included. Slots you added yourself stay.', 'Rebuild', ttBuild);
  });
  $('tt-clear').addEventListener('click', function () {
    var before = S.plan.slice();
    S.plan = S.plan.filter(function (p) { return !p.gen; });
    var n = before.length - S.plan.length;
    persist(); afterPlan();
    toast(n + (n === 1 ? ' built slot removed.' : ' built slots removed.'), function () { S.plan = before; persist(); afterPlan(); });
  });

  /* the timetable grid */
  // Slots that overlap on the same day sit side by side: l is the lane, n the number of lanes in that group.
  function lanes(list) {
    var out = [], group = [], ends = [], groupEnd = -1;
    function close() { group.forEach(function (r) { r.n = ends.length; }); group = []; ends = []; }
    list.forEach(function (p) {
      if (p.start >= groupEnd) close();
      var l = 0;
      while (l < ends.length && ends[l] > p.start) l++;
      ends[l] = slotEnd(p); groupEnd = Math.max(groupEnd, slotEnd(p));
      var r = { p: p, l: l, n: 1 }; group.push(r); out.push(r);
    });
    close();
    return out;
  }
  // Hour bands from lo to hi. Two or more empty hours in a row (school, say) fold into one thin band, so the evening and
  // weekend blocks are not miles apart. y(m) gives the pixel height of a time.
  function ttScale(tm, lo, hi) {
    var used = {}, segs = [], top = 0, h, run;
    tm.forEach(function (p) { for (var k = Math.floor(p.start / 60); k * 60 < slotEnd(p); k++) used[k] = 1; });
    for (h = lo / 60; h < hi / 60; h++) {
      run = 0;
      if (tm.length) while (h + run < hi / 60 && !used[h + run]) run++;
      if (run >= 2) { segs.push({ from: h * 60, to: (h + run) * 60, y: top, gap: true }); top += GAP; h += run - 1; }
      else { segs.push({ from: h * 60, to: h * 60 + 60, y: top }); top += 60 * PPM; }
    }
    return { segs: segs, height: Math.round(top), m: function (px) {   // the time at a height, for a click on empty space
      for (var i = 0; i < segs.length; i++) {
        var g = segs[i], h = g.gap ? GAP : (g.to - g.from) * PPM;
        if (px < g.y + h) return g.gap ? g.to : g.from + Math.max(0, px - g.y) / PPM;
      }
      return hi;
    }, y: function (m) {
      for (var i = 0; i < segs.length; i++) {
        var g = segs[i];
        if (m < g.to) return Math.round(g.y + Math.max(0, m - g.from) * (g.gap ? GAP / (g.to - g.from) : PPM));
      }
      return Math.round(top);
    } };
  }
  var ttScrolled = false;
  function renderGrid() {
    var box = $('tt'), wk = weekKey(), ti = todayIdx(), now = nowMins(), mon = mondayOf(new Date());
    var tm = S.plan.filter(timed), loose = S.plan.filter(function (p) { return !timed(p); });
    var lo = 1440, hi = 0;
    tm.forEach(function (p) { lo = Math.min(lo, p.start); hi = Math.max(hi, slotEnd(p)); });
    if (!tm.length) { lo = 16 * 60; hi = 20 * 60; }
    lo = Math.floor(lo / 60) * 60; hi = Math.ceil(Math.min(hi, 1440) / 60) * 60;
    var sc = ttScale(tm, lo, hi), y = sc.y;
    box.textContent = '';
    box.setAttribute('style', '--h:' + sc.height + 'px');
    var head = el('div', { class: 'tt-head' }, [el('span')]);
    var body = el('div', { class: 'tt-body' }), axis = el('div', { class: 'tt-axis', 'aria-hidden': 'true' });
    sc.segs.forEach(function (g) {
      body.appendChild(el('i', { class: g.gap ? 'tt-gap' : 'tt-line', style: 'top:' + Math.round(g.y) + 'px' + (g.gap ? ';height:' + GAP + 'px' : ''), 'aria-hidden': 'true', title: g.gap ? 'Nothing planned ' + hhmm(g.from) + ' to ' + hhmm(g.to) : '' }));
      axis.appendChild(el('span', { style: 'top:' + Math.round(g.y) + 'px', text: hhmm(g.from) }));
    });
    body.appendChild(el('i', { class: 'tt-line', style: 'top:' + sc.height + 'px', 'aria-hidden': 'true' }));
    axis.appendChild(el('span', { style: 'top:' + sc.height + 'px', text: hhmm(hi) }));
    body.appendChild(axis);
    var any = el('div', { class: 'tt-any' }, [el('span', { class: 'label', text: 'Any time' })]);
    DAYS.forEach(function (name, i) {
      var mine = tm.filter(function (p) { return p.day === i; }).sort(function (a, b) { return a.start - b.start || a.mins - b.mins; });
      var free = loose.filter(function (p) { return p.day === i; }), mins = 0;
      mine.concat(free).forEach(function (p) { mins += p.mins; });
      head.appendChild(el('div', { class: 'tt-day' + (i === ti ? ' today' : '') }, [
        el('b', { text: DAY_NAMES[i] + ' ' + addDays(mon, i).getDate() }),
        el('span', { class: 'num', text: mins ? fmtDur(mins * 60) : '' })
      ]));
      var col = el('div', { class: 'tt-col' + (i === ti ? ' today' : '') });
      lanes(mine).forEach(function (r) {
        var p = r.p, sj = byId(S.subjects, p.subjectId), done = p.doneWeek === wk;
        var live = i === ti && p.start <= now && now < slotEnd(p);
        var hpx = Math.max(14, y(Math.min(slotEnd(p), hi)) - y(p.start) - 2);
        var range = hhmm(p.start) + '\u2013' + hhmm(slotEnd(p)), what = sj ? p.text : '';
        var b = el('button', {
          type: 'button', class: 'tt-slot' + (done ? ' done' : '') + (live ? ' now' : '') + (hpx < 44 ? ' short' : '') + (hpx < 28 ? ' tiny' : ''),
          style: 'top:' + y(p.start) + 'px;height:' + hpx + 'px;--l:' + r.l + ';--n:' + r.n + ';--c:' + subjectColour(sj),
          title: range + ' ' + slotName(p) + (what ? ': ' + what : ''),
          'aria-label': DAYS[i] + ' ' + hhmm(p.start) + ' to ' + hhmm(slotEnd(p)) + ', ' + slotName(p) + (what ? ', ' + what : '') + (done ? ', done' : '')
        }, [
          el('span', { class: 'tt-time', text: range }),
          el('span', { class: 'tt-subj', text: (done ? '\u2713 ' : '') + slotName(p) }),
          el('span', { class: 'tt-what', text: what })
        ]);
        b.addEventListener('click', function () { openSlot(p); });
        col.appendChild(b);
      });
      col.title = 'Click an empty space to add a slot';
      col.addEventListener('click', function (e) {
        if (e.target !== col) return;
        var at = Math.min(1425, Math.floor(sc.m(e.offsetY) / 15) * 15);
        openSlot({ id: uid(), day: i, start: at, mins: S.settings.ttBlock, subjectId: '', text: '', topicId: '', doneWeek: '' }, true);
      });
      if (i === ti && now >= lo && now <= hi) col.appendChild(el('i', { class: 'tt-now', style: 'top:' + y(now) + 'px', 'aria-hidden': 'true' }));
      body.appendChild(col);
      var cell = el('div', { class: 'tt-any-day' });
      free.forEach(function (p) {
        var sj = byId(S.subjects, p.subjectId), done = p.doneWeek === wk, what = sj ? p.text : '';
        var b = el('button', { type: 'button', class: 'tt-chip' + (done ? ' done' : ''), style: '--c:' + subjectColour(sj), title: slotName(p) + (what ? ': ' + what : '') + ' \u00b7 ' + p.mins + ' min' },
          [(done ? '\u2713 ' : '') + slotName(p) + ' \u00b7 ' + p.mins + 'm']);
        b.addEventListener('click', function () { openSlot(p); });
        cell.appendChild(b);
      });
      any.appendChild(cell);
    });
    box.appendChild(head); box.appendChild(body);
    if (loose.length) box.appendChild(any);
    // On a narrow screen the grid scrolls sideways: start with today in view.
    var wrap = box.parentNode, tc = body.children[body.children.length - 7 + ti] || null;
    if (!ttScrolled && tc && wrap.scrollWidth > wrap.clientWidth) { ttScrolled = true; wrap.scrollLeft = Math.max(0, tc.getBoundingClientRect().left - wrap.getBoundingClientRect().left - axis.offsetWidth); }
    $('tt-note').textContent = tm.length ? 'Click a block to move it, change it, tick it off or start the timer. Click an empty space to add a slot there.' : 'No slots with a start time yet. Add one above, or let Orbit build a timetable for you.';
    $('tt-print-title').textContent = 'Revision timetable \u00b7 week of ' + mon.toLocaleDateString(undefined, { day: 'numeric', month: 'long', year: 'numeric' });
  }
  function renderList() {
    var wk = weekKey(), box = $('plan-days'); box.textContent = '';
    DAYS.forEach(function (name, i) {
      var slots = S.plan.filter(function (p) { return p.day === i; }), mins = 0;
      slots.sort(function (a, b) { return (timed(a) ? a.start : 1440) - (timed(b) ? b.start : 1440); });
      slots.forEach(function (p) { mins += p.mins; });
      var head = el('div', { class: 'row-between' }, [el('span', { class: 'label', text: name + (i === todayIdx() ? ' · today' : '') }), el('span', { class: 'label num', text: slots.length ? fmtDur(mins * 60) : '' })]);
      var ul = el('ul', {});
      if (!slots.length) ul.appendChild(el('li', { class: 'empty', text: 'Nothing planned.' }));
      slots.forEach(function (p) {
        var sj = byId(S.subjects, p.subjectId), done = p.doneWeek === wk;
        var cb = el('input', { type: 'checkbox', id: 'plan-' + p.id }); cb.checked = done;
        cb.addEventListener('change', function () { p.doneWeek = cb.checked ? wk : ''; persist(); afterPlan(); });
        var lab = [cb];
        if (timed(p)) lab.push(el('span', { class: 'time', text: hhmm(p.start) }));
        lab.push(el('span', { class: 't', text: p.text || (sj ? sj.name : 'Revision') }));
        var kids = [el('label', {}, lab), el('span', { class: 'tag', text: p.mins + ' min' })];
        if (sj) {
          kids.push(el('span', { class: 'tag', text: sj.name, title: subjectLabel(sj) }));
          var go = el('button', { type: 'button', class: 'btn plain', text: 'Start' });
          go.addEventListener('click', function () { S.ui.subjectId = sj.id; persist(); setView('study'); renderTimer(); });
          kids.push(go);
        }
        var x = el('button', { type: 'button', class: 'x', title: 'Delete', 'aria-label': 'Delete slot', text: '\u00d7' });
        x.addEventListener('click', function () { removeWithUndo(function () { return S.plan; }, p, 'Slot removed.', afterPlan); });
        kids.push(x);
        ul.appendChild(el('li', { class: 'row task' + (done ? ' done' : '') }, kids));
      });
      box.appendChild(el('div', {}, [head, el('div', { class: 'block' }, [ul])]));
    });
  }
  var buildOpened = false;
  function renderPlan() {
    var pv = S.ui.planView === 'list' ? 'list' : 'grid';
    Array.prototype.forEach.call($('plan-seg').children, function (b) { b.setAttribute('aria-pressed', String(b.getAttribute('data-pv') === pv)); });
    $('tt-box').hidden = pv !== 'grid'; $('plan-days').hidden = pv !== 'list'; $('tt-print').hidden = pv !== 'grid';
    $('tt-ics').disabled = !S.plan.some(timed);
    var dsel = $('plan-day');
    if (!dsel.options.length) fillDays(dsel, todayIdx());
    if (!$('plan-start').options.length) fillTimes($('plan-start'), 360, 1425, 15, null, 'Any time');
    fillPlanSubjects($('plan-subject'), $('plan-subject').value);
    if (!buildOpened) { buildOpened = true; $('tt-build').open = !S.plan.some(timed); }   // open the builder on a first visit with no timetable yet
    renderBuild();
    if (pv === 'grid') renderGrid(); else renderList();
    var sug = planSuggestions(), sl = $('plan-suggest'); sl.textContent = '';
    $('plan-suggest-box').hidden = !sug.length;
    sug.forEach(function (r) {
      var sj = null; S.subjects.forEach(function (s) { if (s.name === r.m.subject) sj = s; });
      var add = el('button', { type: 'button', class: 'btn plain', text: 'Add' });
      add.addEventListener('click', function () { addSlot(Number($('plan-day').value), sj ? sj.id : '', r.t.code + ' ' + r.t.title, 30, r.t.id, startVal($('plan-start'))); });
      sl.appendChild(el('li', { class: 'row' }, [el('span', { class: 'grow' }, [r.t.code + ' ' + r.t.title, el('span', { class: 'sec', text: r.m.subject + ' \u00b7 ' + LEVELS[r.t.level] + ' \u00b7 ' + revisedText(r.t) })]), add]));
    });
  }
  Array.prototype.forEach.call($('plan-seg').children, function (b) {
    b.addEventListener('click', function () { S.ui.planView = b.getAttribute('data-pv'); persist(); renderPlan(); });
  });
  $('tt-print').addEventListener('click', function () { window.print(); });
  // A calendar file (iCalendar, RFC 5545): one weekly event per timed slot, starting this week, at local time, with a reminder.
  function icsText(s) { return String(s).replace(/\\/g, '\\\\').replace(/;/g, '\\;').replace(/,/g, '\\,').replace(/\r?\n|\r/g, '\\n'); }
  function icsFold(line) {   // lines longer than 75 bytes (UTF-8) continue on the next line after a space; never splits a character
    var out = '', n = 0;
    Array.from(line).forEach(function (ch) {
      var cp = ch.codePointAt(0), b = cp < 0x80 ? 1 : cp < 0x800 ? 2 : cp < 0x10000 ? 3 : 4;
      if (n + b > 75) { out += '\r\n '; n = 1; }
      out += ch; n += b;
    });
    return out;
  }
  function icsStamp(d, utc) {
    return utc ? d.getUTCFullYear() + pad(d.getUTCMonth() + 1) + pad(d.getUTCDate()) + 'T' + pad(d.getUTCHours()) + pad(d.getUTCMinutes()) + pad(d.getUTCSeconds()) + 'Z'
      : d.getFullYear() + pad(d.getMonth() + 1) + pad(d.getDate()) + 'T' + pad(d.getHours()) + pad(d.getMinutes()) + '00';
  }
  $('tt-ics').addEventListener('click', function () {
    var list = S.plan.filter(timed), mon = mondayOf(new Date()), stamp = icsStamp(new Date(), true);
    if (!list.length) { toast('Add a slot with a start time first.'); return; }
    var L = ['BEGIN:VCALENDAR', 'VERSION:2.0', 'PRODID:-//Orbit//Revision timetable//EN', 'CALSCALE:GREGORIAN', 'X-WR-CALNAME:Revision timetable'];
    list.forEach(function (p) {
      var sj = byId(S.subjects, p.subjectId), a = addDays(mon, p.day);
      a.setHours(0, p.start, 0, 0);
      var z = new Date(a.getTime()); z.setMinutes(z.getMinutes() + p.mins);
      L.push('BEGIN:VEVENT', 'UID:' + p.id.replace(/[^\w-]/g, '') + '@orbit', 'DTSTAMP:' + stamp, 'DTSTART:' + icsStamp(a), 'DTEND:' + icsStamp(z), 'RRULE:FREQ=WEEKLY',
        'SUMMARY:' + icsText(slotName(p) + (sj && p.text ? ': ' + p.text : '')), 'DESCRIPTION:' + icsText('From your Orbit revision timetable.'),
        'BEGIN:VALARM', 'ACTION:DISPLAY', 'DESCRIPTION:' + icsText(slotName(p)), 'TRIGGER:-PT10M', 'END:VALARM', 'END:VEVENT');
    });
    L.push('END:VCALENDAR');
    try {
      var a = document.createElement('a');
      a.href = URL.createObjectURL(new Blob([L.map(icsFold).join('\r\n') + '\r\n'], { type: 'text/calendar' }));
      a.download = 'revision-timetable.ics';
      document.body.appendChild(a); a.click(); a.remove();
      toast('Calendar file downloaded: ' + list.length + (list.length === 1 ? ' weekly event.' : ' weekly events.') + ' Open it to add them to your calendar.');
    } catch (e) { toast('This browser could not create the calendar file.'); }
  });
  $('plan-form').addEventListener('submit', function (e) {
    e.preventDefault();
    var text = $('plan-text').value.trim(), mins = clampMins($('plan-mins').value), st = startVal($('plan-start'));
    if (!text && !$('plan-subject').value) { $('plan-text').focus(); return; }
    addSlot(Number($('plan-day').value), $('plan-subject').value, text, mins, '', st);
    $('plan-text').value = '';
    if (st !== null && Math.ceil((st + mins) / 15) * 15 <= 1425) $('plan-start').value = String(Math.ceil((st + mins) / 15) * 15);   // ready for the next slot straight after
  });

  /* editing one slot */
  var slotEdit = null, slotNew = false;
  function openSlot(p, isNew) {
    var d = $('slot-sheet');
    if (!d.showModal) return;
    slotEdit = p; slotNew = !!isNew;
    $('slot-title').textContent = isNew ? 'New slot' : slotName(p);
    $('slot-del').hidden = !!isNew; $('slot-done-row').hidden = !!isNew;
    fillDays($('slot-day'), p.day);
    fillTimes($('slot-start'), 360, 1425, 15, timed(p) ? p.start : null, 'Any time');
    $('slot-mins').value = String(p.mins);
    fillPlanSubjects($('slot-subject'), p.subjectId);
    $('slot-text').value = p.text || '';
    $('slot-done').checked = p.doneWeek === weekKey();
    $('slot-go').hidden = isNew || !byId(S.subjects, p.subjectId);
    d.showModal();
    if (isNew) $('slot-subject').focus();
  }
  $('slot-sheet').addEventListener('close', function () { slotEdit = null; });
  $('slot-close').addEventListener('click', function () { $('slot-sheet').close(); });
  $('slot-form').addEventListener('submit', function (e) {
    e.preventDefault();
    var p = slotEdit;
    if (!p) return;
    var was = [p.day, p.start, p.mins, p.subjectId, p.text].join('|'), wasTopic = [p.subjectId, p.text].join('|');
    var st = startVal($('slot-start'));
    p.day = Number($('slot-day').value);
    if (st === null) delete p.start; else p.start = st;
    p.mins = clampMins($('slot-mins').value);
    p.subjectId = $('slot-subject').value;
    p.text = $('slot-text').value.trim();
    p.doneWeek = $('slot-done').checked ? weekKey() : '';
    if ([p.subjectId, p.text].join('|') !== wasTopic) p.topicId = '';
    if ([p.day, p.start, p.mins, p.subjectId, p.text].join('|') !== was) delete p.gen;   // a built block you change by hand is yours now, so a rebuild leaves it alone
    if (slotNew) S.plan.push(p);
    $('slot-sheet').close();
    persist(); afterPlan();
  });
  $('slot-go').addEventListener('click', function () {
    var sj = slotEdit && byId(S.subjects, slotEdit.subjectId);
    $('slot-sheet').close();
    if (!sj) return;
    S.ui.subjectId = sj.id; persist(); setView('study'); renderTimer();
  });
  $('slot-del').addEventListener('click', function () {
    var p = slotEdit;
    $('slot-sheet').close();
    if (p) removeWithUndo(function () { return S.plan; }, p, 'Slot removed.', afterPlan);
  });

  /* ---------- orbit: habits, a week grid per habit, and a five-week constellation ---------- */
  var DAY_SHORT = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'], newHabitDays = [0, 1, 2, 3, 4, 5, 6];
  function dayIdx(d) { return (d.getDay() + 6) % 7; }
  function isSched(hb, d) { return hb.days.indexOf(dayIdx(d)) >= 0; }
  function toggleHabit(hb, key) {
    var i = hb.done.indexOf(key);
    if (i >= 0) hb.done.splice(i, 1); else hb.done.push(key);
    persist(); renderOrbit();
  }
  function renderOrbit() {
    var dsel = $('habit-days'); dsel.textContent = '';
    DAY_SHORT.forEach(function (n, i) {
      var b = el('button', { type: 'button', text: n, 'aria-pressed': String(newHabitDays.indexOf(i) >= 0) });
      b.addEventListener('click', function () {
        var at = newHabitDays.indexOf(i);
        if (at >= 0) { if (newHabitDays.length > 1) newHabitDays.splice(at, 1); } else newHabitDays.push(i);
        renderOrbit();
      });
      dsel.appendChild(b);
    });
    var now = new Date(), todayKey = dkey(now), ws = mondayOf(now), habits = S.habits;

    var tl = $('habit-today'); tl.textContent = '';
    var todays = habits.filter(function (hb) { return isSched(hb, now); });
    if (!habits.length) tl.appendChild(el('li', { class: 'empty', text: 'No habits yet. Add the first one above.' }));
    else if (!todays.length) tl.appendChild(el('li', { class: 'empty', text: 'Nothing scheduled today.' }));
    todays.forEach(function (hb) {
      var box = el('input', { type: 'checkbox', id: 'habit-' + hb.id }), done = hb.done.indexOf(todayKey) >= 0;
      box.checked = done;
      box.addEventListener('change', function () { toggleHabit(hb, todayKey); });
      tl.appendChild(el('li', { class: 'row task' + (done ? ' done' : '') }, [el('label', {}, [box, el('span', { class: 't', text: hb.name })])]));
    });

    var cards = $('habit-cards'); cards.textContent = '';
    habits.forEach(function (hb) {
      var week = el('div', { class: 'orbit-week' }), sched = 0, did = 0;
      for (var i = 0; i < 7; i++) {
        var d = addDays(ws, i), k = dkey(d), on = isSched(hb, d), future = k > todayKey, ticked = hb.done.indexOf(k) >= 0;
        if (on && !future) { sched++; if (ticked) did++; }
        var t = el('button', { type: 'button', class: 'wtile ' + (ticked ? 'l4' : 'l0') + (on ? '' : ' off') + (k === todayKey ? ' today' : ''), 'aria-pressed': String(ticked),
          'aria-label': hb.name + ', ' + DAY_SHORT[i] + (ticked ? ', done' : on ? ', not done' : ', not scheduled'), title: DAY_SHORT[i] });
        t.disabled = future;
        (function (key) { t.addEventListener('click', function () { toggleHabit(hb, key); }); })(k);
        week.appendChild(t);
      }
      var s30 = 0, d30 = 0;
      for (var j = 0; j < 30; j++) { var dd = addDays(now, -j); if (isSched(hb, dd)) { s30++; if (hb.done.indexOf(dkey(dd)) >= 0) d30++; } }
      var x = el('button', { type: 'button', class: 'x', title: 'Delete', 'aria-label': 'Delete ' + hb.name, text: '\u00d7' });
      x.addEventListener('click', function () { removeWithUndo(function () { return S.habits; }, hb, 'Habit deleted.', renderOrbit); });
      cards.appendChild(el('div', { class: 'block pad orbit-card' }, [
        el('div', { class: 'row-between' }, [el('strong', { text: hb.name }), x]),
        week,
        el('span', { class: 'label', text: hb.days.length === 7 ? 'Every day' : hb.days.slice().sort().map(function (n) { return DAY_SHORT[n]; }).join(', ') }),
        el('span', { class: 'note', text: 'This week: ' + did + ' of ' + sched + ' so far. Last 30 days: ' + (s30 ? Math.round(d30 / s30 * 100) + '%' : 'none scheduled') + '.' })
      ]));
    });

    $('habit-sky-box').hidden = !habits.length;
    var sky = $('habit-sky'); sky.textContent = '';
    var start = addDays(ws, -28);
    for (var n = 0; n < 35; n++) {
      var day = addDays(start, n), key = dkey(day), future2 = key > todayKey, sc = 0, dn = 0;
      habits.forEach(function (hb) { if (isSched(hb, day)) { sc++; if (hb.done.indexOf(key) >= 0) dn++; } });
      var lvl = sc ? Math.ceil(4 * dn / sc) : 0;
      sky.appendChild(el('span', { class: 'wtile l' + lvl + (key === todayKey ? ' today' : '') + (future2 ? ' future' : ''), role: 'img',
        'aria-label': day.toLocaleDateString(undefined, { weekday: 'long', day: 'numeric', month: 'long' }) + (future2 ? '' : ': ' + dn + ' of ' + sc + ' habits'), title: key }));
    }
  }
  $('habit-name').addEventListener('input', function () { $('habit-add').disabled = !$('habit-name').value.trim(); });
  $('habit-form').addEventListener('submit', function (e) {
    e.preventDefault();
    var name = $('habit-name').value.trim(); if (!name) return;
    S.habits.push({ id: uid(), name: name, days: newHabitDays.slice().sort(), done: [] });
    $('habit-name').value = ''; $('habit-add').disabled = true; persist(); renderOrbit();
  });

  /* ---------- right bar: session aquarium, week map, bonsai, up next ---------- */
  var reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  var side = { fish: {}, colours: {}, tree: null, goalFrac: 0, garden: [], buddy: '', buddyCycle: -1 };
  function cssVar(n) { return getComputedStyle(document.documentElement).getPropertyValue(n).trim(); }
  function showTip(text, x, y) {
    var tp = $('tip'); tp.textContent = text; tp.hidden = false;
    tp.style.left = Math.max(8, Math.min(x + 12, innerWidth - tp.offsetWidth - 8)) + 'px';
    tp.style.top = Math.min(y + 16, innerHeight - tp.offsetHeight - 8) + 'px';
  }
  function hideTip() { $('tip').hidden = true; }
  function fitCanvas(cv) {
    var d = Math.min(2, window.devicePixelRatio || 1), w = cv.clientWidth, h = cv.clientHeight;
    if (cv.width !== Math.round(w * d) || cv.height !== Math.round(h * d)) { cv.width = Math.round(w * d); cv.height = Math.round(h * d); }
    var c = cv.getContext('2d'); c.setTransform(d, 0, 0, d, 0, 0); c.clearRect(0, 0, w, h);
    return { c: c, w: w, h: h };
  }

  function renderSide() {
    for (var i = 1; i <= 6; i++) side.colours[i] = cssVar('--subj-' + i);
    side.colours.ink = cssVar('--text-3'); side.colours.line = cssVar('--separator'); side.colours.accent = cssVar('--accent');
    renderWeekMap(); syncFish(); renderUpNext(); renderGoal(); renderZooNote(); renderSound(); updateClock();
    if (reduceMotion) { drawSide(0); if ($("blob").offsetParent) drawBlob(0); }
  }

  // Week map: five weeks of tiles, brighter the more you studied that day.
  function renderWeekMap() {
    var box = $('wmap'); box.textContent = '';
    DAY_NAMES.forEach(function (n) { box.appendChild(el('span', { class: 'wday', text: n.charAt(0), 'aria-hidden': 'true' })); });
    var now = new Date(), todayKey = dkey(now), start = addDays(mondayOf(now), -28), tot = {}, cnt = {};
    S.sessions.forEach(function (s) { var k = sessionDay(s); tot[k] = (tot[k] || 0) + s.seconds; cnt[k] = (cnt[k] || 0) + 1; });
    for (var i = 0; i < 35; i++) {
      var d = addDays(start, i), k = dkey(d), sec = tot[k] || 0, n = cnt[k] || 0, future = k > todayKey;
      var lvl = !sec ? 0 : sec < 1800 ? 1 : sec < 3600 ? 2 : sec < 7200 ? 3 : 4;
      var label = d.toLocaleDateString(undefined, { weekday: 'short', day: 'numeric', month: 'short' }) +
        (future ? '' : ' · ' + (sec ? fmtDur(sec) + ' · ' + n + (n === 1 ? ' session' : ' sessions') : 'no study'));
      var t = el('span', { class: 'wtile l' + lvl + (k === todayKey ? ' today' : '') + (future ? ' future' : ''), role: 'img', 'aria-label': label, tabindex: future ? '-1' : '0' });
      (function (t, label) {
        t.addEventListener('mousemove', function (e) { showTip(label, e.clientX, e.clientY); });
        t.addEventListener('mouseleave', hideTip);
        t.addEventListener('focus', function () { var r = t.getBoundingClientRect(); showTip(label, r.left, r.bottom); });
        t.addEventListener('blur', hideTip);
      })(t, label);
      box.appendChild(t);
    }
  }

  // Aquarium: one fish per session this week, in its subject's colour; longer sessions make bigger fish.
  var FISH = [["...xx..", "x.xxxxx", "xxxxxex", "x.xxxxx", "...xx.."], ["x..xx..", ".xxxxxx", "xxxxxex", ".xxxxxx", "x..xx.."]];
  function syncFish() {
    var ws = dkey(mondayOf(new Date())), keep = {};
    S.sessions.forEach(function (s) {
      if (sessionDay(s) < ws) return;
      var sj = byId(S.subjects, s.subjectId), ac = byId(S.activities, s.activityId), f = side.fish[s.id];
      if (!f) f = side.fish[s.id] = { x: Math.random() * 200, y: 10 + Math.random() * 60, dir: Math.random() < 0.5 ? -1 : 1, sp: 0.25 + Math.random() * 0.35, ph: Math.random() * 6 };
      f.size = s.seconds < 1200 ? 2 : s.seconds < 2700 ? 3 : 4;
      f.col = sj ? (sj.c || 0) % 6 + 1 : 0;
      f.label = (sj ? sj.name : 'Removed subject') + ' · ' + (ac ? ac.name : 'Removed activity') + ' · ' + fmtDur(s.seconds) + ' · ' + new Date(s.at).toLocaleDateString(undefined, { weekday: 'short' });
      keep[s.id] = f;
    });
    side.fish = keep;
    $('tank-empty').hidden = Object.keys(keep).length > 0;
  }
  function drawTank(t, move) {
    var g = fitCanvas($('tank')), c = g.c, w = g.w, h = g.h, T = 3, sand = h - 8;
    for (var x = 0; x < w; x += T) {                                     // dithered sand
      c.fillStyle = (x / T) % 2 ? '#A8844F' : '#C9A46A'; c.fillRect(x, sand + ((x / T) % 3 ? 2 : 0), T, h);
    }
    [0.15, 0.55, 0.85].forEach(function (p, i) {                          // swaying weed
      for (var j = 0; j < 6 + i * 2; j++) {
        c.fillStyle = j % 2 ? '#2ED6A0' : '#1F9E78';
        c.fillRect(Math.round(w * p + Math.sin(t / 700 + j * 0.6 + i) * j * 0.45), sand - (j + 1) * T, T, T);
      }
    });
    for (var b = 0; b < 4; b++) {                                         // bubbles
      var by = sand - ((t / 22 + b * 37) % sand);
      c.fillStyle = 'rgba(160, 220, 255, 0.55)'; c.fillRect(Math.round(w * (0.2 + b * 0.2) + Math.sin(t / 300 + b) * 2), Math.round(by), 2, 2);
    }
    Object.keys(side.fish).forEach(function (id) {
      var f = side.fish[id], s = f.size, fw = 7 * s, fh = 5 * s;
      if (move) {
        f.x += f.dir * f.sp;
        if (f.x < 2) { f.x = 2; f.dir = 1; } if (f.x > w - fw - 2) { f.x = w - fw - 2; f.dir = -1; }
        if (Math.random() < 0.002) f.dir = -f.dir;
      }
      f.y = Math.min(Math.max(f.y, 4), sand - fh - 2);
      var fy = f.y + Math.sin(t / 600 + f.ph) * 2, rows = FISH[Math.floor(t / 260 + f.ph) % 2];
      f.box = { x: f.x, y: fy, w: fw, h: fh };
      rows.forEach(function (r, ry) {
        for (var rx = 0; rx < 7; rx++) {
          var ch = r.charAt(f.dir > 0 ? rx : 6 - rx); if (ch === '.') continue;
          c.fillStyle = ch === 'e' ? '#0B0F1C' : (side.colours[f.col] || side.colours.ink);
          c.fillRect(Math.round(f.x + rx * s), Math.round(fy + ry * s), s, s);
        }
      });
    });
  }

  // Bonsai: an orange sakura in a clay pot; canopy sways with the wind and petals blow away.
  function rng(seed) { return function () { seed = (seed * 16807) % 2147483647; return (seed - 1) / 2147483646; }; }
  var PETAL = ['#B8461F', '#E8622C', '#FF8A3D', '#FFB061', '#FFD7A0'];
  function buildTree(cols, rows) {
    var r = rng(7), cx = Math.floor(cols / 2), gy = rows - 3, px = [], leaves = [];
    function dot(x, y, col) { px.push({ x: Math.round(x), y: Math.round(y), c: col }); }
    function limb(a, b, ctl, w0, w1) {                                     // a curved branch, thick to thin
      for (var i = 0; i <= 40; i++) {
        var u = i / 40, x = (1 - u) * (1 - u) * a[0] + 2 * (1 - u) * u * ctl[0] + u * u * b[0], y = (1 - u) * (1 - u) * a[1] + 2 * (1 - u) * u * ctl[1] + u * u * b[1];
        var wd = w0 + (w1 - w0) * u;
        for (var k = -wd / 2; k <= wd / 2; k += 1) dot(x + k, y, k < -wd / 2 + 1 ? '#8A5638' : k > wd / 2 - 1 ? '#3E2418' : '#5E3824');
      }
    }
    // pot, soil and moss
    for (var y = 0; y < 6; y++) for (var x = -12 + Math.floor(y / 2); x <= 12 - Math.floor(y / 2); x++) dot(cx + x, gy - 6 + y, y === 0 ? '#B5653F' : x > 8 - y / 2 ? '#5E2E1C' : '#8C4A2F');
    for (var x2 = -11; x2 <= 11; x2++) dot(cx + x2, gy - 7, r() < 0.35 ? '#5E8C3A' : '#3B2416');
    limb([cx, gy - 7], [cx + 2, gy - 30], [cx - 12, gy - 18], 5, 2.5);       // trunk
    limb([cx - 5, gy - 15], [cx - 18, gy - 21], [cx - 12, gy - 14], 2.5, 1);
    limb([cx + 1, gy - 23], [cx + 14, gy - 27], [cx + 8, gy - 22], 2, 1);
    limb([cx + 2, gy - 29], [cx - 2, gy - 37], [cx + 3, gy - 34], 2, 1);
    limb([cx + 1, gy - 27], [cx - 10, gy - 31], [cx - 4, gy - 27], 1.5, 1);
    [[cx - 19, gy - 24, 7, 4.5], [cx + 15, gy - 30, 7.5, 4.5], [cx - 2, gy - 41, 9, 5.5], [cx - 11, gy - 34, 6, 4], [cx + 7, gy - 37, 6, 4]].forEach(function (cl) {
      for (var yy = -cl[3] - 1; yy <= cl[3] + 1; yy++) for (var xx = -cl[2] - 1; xx <= cl[2] + 1; xx++) {
        var d = (xx * xx) / (cl[2] * cl[2]) + (yy * yy) / (cl[3] * cl[3]) + (r() - 0.5) * 0.45;
        if (d > 1 || r() < 0.06) continue;
        var shade = Math.max(0, Math.min(4, Math.round(2 - yy / cl[3] * 1.3 - xx / cl[2] * 0.5 + (r() - 0.5) * 1.4)));
        leaves.push({ x: cl[0] + xx, y: cl[1] + yy, c: r() < 0.04 ? '#FFE9D2' : PETAL[shade], hf: Math.min(1, (gy - (cl[1] + yy)) / 42), edge: d > 0.65, ph: r() * 6 });
      }
    });
    return { cols: cols, rows: rows, gy: gy, cx: cx, px: px, leaves: leaves, petals: [], streaks: [] };
  }
  function wind(t) { var g = Math.pow(Math.max(0, Math.sin(t / 5200)), 6) * 1.6; return 0.45 * Math.sin(t / 2300) + 0.3 * Math.sin(t / 870 + 1.3) + g; }
  function drawTree(t, move) {
    var g = fitCanvas($('tree')), c = g.c, T = Math.max(2, Math.min(4, Math.floor(g.h / 54))), cols = Math.floor(g.w / T), rows = Math.floor(g.h / T);
    if (!side.tree || side.tree.cols !== cols || side.tree.rows !== rows) side.tree = buildTree(cols, rows);
    var tr = side.tree, wv = wind(t), ox = (g.w - cols * T) / 2;
    drawSky(c, g.w, g.h, T, t);
    c.fillStyle = '#2B1D16'; c.fillRect(0, (tr.gy + 1) * T, g.w, g.h);       // table
    c.fillStyle = side.colours.line;                                       // table line
    c.fillRect(0, (tr.gy + 1) * T, g.w, 1);
    tr.px.forEach(function (p) { c.fillStyle = p.c; c.fillRect(ox + p.x * T, p.y * T, T, T); });
    var bloom = 0.4 + 0.6 * side.goalFrac;                                 // canopy fills out as the daily goal is reached
    tr.leaves.forEach(function (l) {
      if (l.ph / 6 > bloom) return;
      var dx = wv * Math.pow(l.hf, 1.3) * 2.4 * T + (l.edge ? Math.sin(t / 260 + l.ph) * 0.6 : 0);
      c.fillStyle = l.c; c.fillRect(Math.round(ox + l.x * T + dx), l.y * T, T, T);
    });
    if (move) {
      if (tr.petals.length < 70 && Math.random() < 0.18 + Math.max(0, wv) * 0.25) {
        var src = tr.leaves[Math.floor(Math.random() * tr.leaves.length)];
        tr.petals.push({ x: src.x, y: src.y, vx: 0, c: src.c, ph: Math.random() * 6, life: 1, landed: false });
      }
      if (tr.streaks.length < 3 && Math.abs(wv) > 0.55 && Math.random() < 0.03)
        tr.streaks.push({ x: wv > 0 ? -8 : cols + 8, y: 4 + Math.random() * (tr.gy - 12), len: 4 + Math.floor(Math.random() * 6) });
    }
    tr.petals = tr.petals.filter(function (p) {
      if (move) {
        if (!p.landed) {
          p.vx += (wv * 0.22 - p.vx) * 0.04;
          p.x += p.vx + Math.sin(t / 240 + p.ph) * 0.04; p.y += 0.12 + Math.sin(t / 310 + p.ph) * 0.03;
          if (p.y >= tr.gy && Math.abs(p.x - tr.cx) < cols * 0.48) { p.y = tr.gy; p.landed = true; }
        } else p.life -= 0.006;
      }
      c.globalAlpha = Math.max(0, p.life);
      c.fillStyle = p.c; c.fillRect(Math.round(ox + p.x * T), Math.round(p.y * T), Math.sin(t / 200 + p.ph) > 0.3 ? T : T * 0.6, T * 0.75);
      c.globalAlpha = 1;
      return p.life > 0 && p.x > -2 && p.x < cols + 2 && p.y < tr.rows;
    });
    tr.streaks = tr.streaks.filter(function (s) {                          // gusts drawn as faint lines
      if (move) s.x += wv * 0.9;
      c.fillStyle = side.colours.ink; c.globalAlpha = 0.35;
      c.fillRect(ox + s.x * T, s.y * T + T / 2, s.len * T, 1); c.globalAlpha = 1;
      return s.x > -12 && s.x < cols + 12;
    });
  }

  /* ---------- focus sound: rain and fire are real recordings (sounds/, CC0 from OpenGameArt); white and brown noise are made in the browser ---------- */
  var SOUNDS = [['white', 'White'], ['rain', 'Rain'], ['brown', 'Brown'], ['fire', 'Fire']];
  var SOUND_GAIN = { white: 0.3, rain: 0.6, brown: 0.55, fire: 0.8 };
  var SAMPLE_FILE = { rain: 'sounds/rain.mp3', fire: 'sounds/fire.ogg' };
  var samples = {}, sndToken = 0;
  var snd = { kind: 'off', srcs: [], gain: null };
  function soundVol() { return Math.min(1, Math.max(0, Number(S.ui.volume) / 100 || 0)); }
  function noiseBuf(brown) {
    var n = audioCtx.sampleRate * 4, buf = audioCtx.createBuffer(1, n, audioCtx.sampleRate), d = buf.getChannelData(0), last = 0;
    for (var i = 0; i < n; i++) {
      var w = Math.random() * 2 - 1;
      if (brown) { last = (last + 0.02 * w) / 1.02; d[i] = last * 3.5; } else d[i] = w;
    }
    return buf;
  }
  function loadSample(kind) {   // resolves to an AudioBuffer, or null when the file cannot be loaded (e.g. opened from a file)
    if (!samples[kind]) samples[kind] = fetch(SAMPLE_FILE[kind]).then(function (r) { if (!r.ok) throw new Error('missing'); return r.arrayBuffer(); })
      .then(function (a) { return new Promise(function (ok, no) { audioCtx.decodeAudioData(a, ok, no); }); })
      .catch(function () { delete samples[kind]; return null; });
    return samples[kind];
  }
  function stopSound() {
    sndToken++;
    snd.srcs.forEach(function (s) { try { s.stop(); } catch (e) {} });
    try { if (snd.gain) snd.gain.disconnect(); } catch (e) {}
    snd.srcs = []; snd.gain = null; snd.kind = 'off';
  }
  function startSample(kind, buf) {   // fire plays the short loop twice at different speeds, so the pattern does not repeat obviously
    var gain = audioCtx.createGain(); gain.gain.value = soundVol() * SOUND_GAIN[kind]; gain.connect(audioCtx.destination);
    (kind === 'fire' ? [1, 0.83] : [1]).forEach(function (rate, i) {
      var src = audioCtx.createBufferSource(), g = audioCtx.createGain();
      src.buffer = buf; src.loop = true; src.playbackRate.value = rate; g.gain.value = i ? 0.7 : 1;
      src.connect(g); g.connect(gain); src.start(0, Math.random() * buf.duration); snd.srcs.push(src);
    });
    snd.gain = gain;
  }
  function startNoise(kind) {   // the built-in fallback for rain and fire, and the real thing for white and brown
    var src = audioCtx.createBufferSource(), gain = audioCtx.createGain(), node = src, f;
    src.buffer = noiseBuf(kind === 'brown' || kind === 'fire'); src.loop = true;
    if (kind === 'rain') {
      var hp = audioCtx.createBiquadFilter(); hp.type = 'highpass'; hp.frequency.value = 700;
      f = audioCtx.createBiquadFilter(); f.type = 'lowpass'; f.frequency.value = 4500;
      src.connect(hp); hp.connect(f); node = f;
    } else if (kind === 'fire') {
      f = audioCtx.createBiquadFilter(); f.type = 'lowpass'; f.frequency.value = 900; src.connect(f); node = f;
    }
    node.connect(gain); gain.connect(audioCtx.destination);
    gain.gain.value = soundVol() * (kind === 'rain' ? 0.5 : kind === 'fire' ? 0.55 : SOUND_GAIN[kind]);
    src.start(); snd.srcs.push(src); snd.gain = gain;
  }
  function setSound(kind) {
    stopSound();
    if (kind !== 'off') {
      unlockAudio();
      if (!audioCtx) toast('This browser cannot play sound.');
      else try {
        snd.kind = kind;
        if (SAMPLE_FILE[kind]) {
          var mine = sndToken;
          loadSample(kind).then(function (buf) {
            if (mine !== sndToken) return;               // the person switched sound while it loaded
            try { if (buf) startSample(kind, buf); else startNoise(kind); } catch (e) { stopSound(); renderSound(); toast('This browser could not start the sound.'); }
          });
        } else startNoise(kind);
      } catch (e) { stopSound(); toast('This browser could not start the sound.'); }
    }
    renderSound();
  }
  function renderSound() {
    Array.prototype.forEach.call($('snd-seg').children, function (b) { b.setAttribute('aria-pressed', String(b.getAttribute('data-snd') === snd.kind)); });
    $('snd-vol').value = Math.round(soundVol() * 100);
  }
  SOUNDS.forEach(function (s) {
    var b = el('button', { type: 'button', 'data-snd': s[0], text: s[1] });
    b.addEventListener('click', function () { setSound(snd.kind === s[0] ? 'off' : s[0]); });
    $('snd-seg').appendChild(b);
  });
  $('snd-vol').addEventListener('input', function (e) {
    S.ui.volume = String(e.target.value);
    if (snd.gain) snd.gain.gain.value = soundVol() * SOUND_GAIN[snd.kind];
  });
  $('snd-vol').addEventListener('change', persist);

  /* ---------- pocket zoo and break buddy: animals unlocked by total study time (never reset, no streaks) ---------- */
  var ZOO = [['butterfly', 0.5], ['jellyfish', 2], ['frog', 5], ['crab', 10], ['koi', 20], ['dragonfly', 35], ['crane', 50]];
  var STEP = { butterfly: 70, jellyfish: 130, dragonfly: 50, koi: 100, frog: 500, crane: 100, crab: 400 };   // ms per animation frame
  var TIPS = ['Look at something far away for 20 seconds.', 'Drink some water.', 'Stand up and stretch.', 'Roll your shoulders back and unclench your jaw.', 'Take five slow breaths.', 'Walk to another room and back.'];
  function totalHours() { return sumSeconds(S.sessions) / 3600; }
  function unlockedKeys() { var h = totalHours(); return ZOO.filter(function (z) { return h >= z[1]; }).map(function (z) { return z[0]; }); }
  function newlyUnlocked(sec) {                                              // animals whose threshold this session just crossed
    var after = totalHours(), before = after - sec / 3600;
    return ZOO.filter(function (z) { return before < z[1] && after >= z[1]; }).map(function (z) { return SPRITES[z[0]].name; });
  }
  function drawSprite(c, key, x, y, s, frame, dir, locked) {
    var sp = SPRITES[key], cells = sp.cells[frame % sp.cells.length], w = sp.w * s, h = sp.h * s, gap = s >= 3 ? 1 : 0;
    for (var i = 0; i < cells.length; i++) {
      var q = cells[i], cx = dir < 0 ? sp.w - 1 - q.x : q.x;
      c.fillStyle = locked ? 'rgba(150, 165, 205, 0.3)' :
        sp.pal[q.type === 3 ? 5 : q.type === 2 ? 0 : q.type === 1 ? 4 : q.type === 4 ? 3 : Math.max(1, Math.min(4, Math.round(1.2 + q.edge * 2.2)))];
      c.fillRect(Math.round(x - w / 2 + cx * s), Math.round(y - h / 2 + q.y * s), s - gap, s - gap);
    }
  }
  function drawZoo(t) {
    var g = fitCanvas($('zoo')), c = g.c, hrs = totalHours(), cw = g.w / 4, ch = g.h / 2;
    c.font = '500 10px ui-monospace, Consolas, monospace'; c.textAlign = 'center';
    ZOO.forEach(function (z, i) {
      var col = i % 4, row = Math.floor(i / 4), cx = cw * (col + 0.5), cy = ch * (row + 0.5) - 6, open = hrs >= z[1], sp = SPRITES[z[0]];
      var s = Math.max(1, Math.floor(Math.min(cw * 0.9 / sp.w, ch * 0.5 / sp.h)));
      drawSprite(c, z[0], cx, cy + (open ? Math.sin(t / 700 + i) * 2 : 0), s, open ? Math.floor(t / STEP[z[0]]) : 0, 1, !open);
      c.fillStyle = side.colours.ink; c.fillText(open ? SPRITES[z[0]].name : z[1] + 'h', cx, cy + sp.h * s / 2 + 14);
    });
  }
  function renderZooNote() {
    $('zoo-note').textContent = unlockedKeys().length + ' of ' + ZOO.length + ' unlocked · ' + fmtDur(Math.round(totalHours() * 3600)) + ' studied in total';
  }
  $('zoo').addEventListener('mousemove', function (e) {
    var r = $('zoo').getBoundingClientRect(), i = Math.floor((e.clientX - r.left) / (r.width / 4)) + 4 * Math.floor((e.clientY - r.top) / (r.height / 2)), z = ZOO[i];
    if (!z) { hideTip(); return; }
    var hrs = totalHours();
    showTip(SPRITES[z[0]].name + (hrs >= z[1] ? ' · unlocked' : ' · unlocks after ' + z[1] + 'h of study (' + fmtDur(Math.round((z[1] - hrs) * 3600)) + ' to go)'), e.clientX, e.clientY);
  });
  $('zoo').addEventListener('mouseleave', hideTip);

  // Break buddy: during a running Pomodoro break, an animal keeps you company and suggests something to do.
  function onBreak() { return T.mode === 'pomodoro' && T.phase !== 'focus' && T.running; }
  function renderBuddy(txt) {
    var box = $('buddy'), show = onBreak();
    box.hidden = !show; if (!show) { side.buddyCycle = -1; return; }
    if (side.buddyCycle !== T.cycle) {
      var pool = unlockedKeys(); if (!pool.length) pool = ['butterfly'];
      side.buddy = pool[Math.floor(Math.random() * pool.length)]; side.buddyCycle = T.cycle;
    }
    $('buddy-lbl').textContent = T.phase === 'long' ? 'Long break' : 'Short break';
    $('buddy-time').textContent = txt;
    $('buddy-tip').textContent = TIPS[T.cycle % TIPS.length];
    if (reduceMotion) drawBuddy(0);
  }
  function drawBuddy(t) {
    var g = fitCanvas($('buddy-cv')), sp = SPRITES[side.buddy || 'butterfly'];
    var s = Math.max(2, Math.floor(Math.min(g.w * 0.9 / sp.w, g.h * 0.8 / sp.h)));
    drawSprite(g.c, side.buddy || 'butterfly', g.w / 2, g.h / 2 + Math.sin(t / 500) * 3, s, Math.floor(t / (STEP[side.buddy] || 100)), 1, false);
  }

  // Neglected subject: the one you have gone longest without studying or revising (needs at least one past session or revised topic).
  var NEGLECT_DAYS = 5;
  function neglected() {
    var best = null;
    S.subjects.forEach(function (s) {
      var last = '';
      S.sessions.forEach(function (x) { if (x.subjectId === s.id) { var k = sessionDay(x); if (k > last) last = k; } });
      S.modules.forEach(function (m) { if (m.subject === s.name) m.topics.forEach(function (t) { if (t.revised && t.revised > last) last = t.revised; }); });
      if (!last) return;
      var d = daysSince(last);
      if (d >= NEGLECT_DAYS && (!best || d > best.d)) best = { s: s, d: d };
    });
    return best;
  }
  // Up next: a neglected subject, open school tasks, personal chores, then topics due for revision.
  function renderUpNext() {
    var box = $('upnext'); box.textContent = '';
    var tasks = S.tasks.filter(function (t) { return !t.done; }).slice(0, 3);
    var chores = S.chores.filter(function (t) { return !t.done; }).slice(0, 2), due = [];
    myMods().forEach(function (m) { m.topics.forEach(function (t) { if (isDue(t)) due.push(t); }); });
    due.sort(function (a, b) { return (a.revised || '') < (b.revised || '') ? -1 : 1; });
    function row(lead, text, kind, cls, go, tip) {
      var b = el('button', { type: 'button', class: 'row nx', title: tip || '' }, [lead, el('span', { class: 'grow', text: text }), el('span', { class: cls, text: kind })]);
      b.addEventListener('click', go); box.appendChild(b);
    }
    var nx = ttNext();
    if (nx) {
      var nsj = byId(S.subjects, nx.p.subjectId);
      row(el('i', { class: 'sdot', style: '--c:' + subjectColour(nsj) }), slotName(nx.p) + (nsj && nx.p.text ? ': ' + nx.p.text : ''), nx.live ? 'Now' : hhmm(nx.p.start), 'kind',
        function () { if (nsj) { S.ui.subjectId = nsj.id; persist(); setView('study'); renderTimer(); } else setView('plan'); },
        'On your timetable: ' + hhmm(nx.p.start) + ' to ' + hhmm(slotEnd(nx.p)) + '. Click to pick it for your next session.');
    }
    var idle = neglected();
    if (idle) row(el('i', { class: 'sdot', style: '--c:' + subjectColour(idle.s) }), idle.s.name, idle.d + 'd idle', 'kind idle',
      function () { S.ui.subjectId = idle.s.id; persist(); setView('study'); renderTimer(); },
      idle.s.name + ': ' + idle.d + ' days since you studied or revised it. Click to pick it for your next session.');
    tasks.forEach(function (t) {
      var sj = t.subjectId ? byId(S.subjects, t.subjectId) : null;
      row(el('i', { class: 'sdot', style: '--c:' + subjectColour(sj) }), t.text, 'Task', 'kind', function () { S.ui.taskList = 'school'; setView('tasks'); });
    });
    chores.forEach(function (t) {
      row(el('i', { class: 'sdot', style: '--c:var(--text-3)' }), t.text, 'Home', 'kind', function () { S.ui.taskList = 'personal'; setView('tasks'); });
    });
    due.slice(0, 3).forEach(function (t) {
      row(el('span', { class: 'kcode', text: t.code }), t.title, 'Due', 'kind due', function () { S.ui.topicFilter = 'attention'; setView('topics'); });
    });
    if (!nx && !idle && !tasks.length && !chores.length && !due.length) box.appendChild(el('p', { class: 'empty', text: 'Nothing waiting. Add a task or rate a topic.' }));
    $('nx-start').disabled = T.running;
    $('nx-start').textContent = T.running ? 'Timer running' : 'Start focusing';
  }

  // A row of 20 square tiles, filled left to right.
  function pixBar(box, frac) {
    if (box.children.length !== 20) { box.textContent = ''; for (var i = 0; i < 20; i++) box.appendChild(el('i')); }
    var lit = Math.round(Math.max(0, Math.min(1, frac)) * 20);
    for (var j = 0; j < 20; j++) box.children[j].className = j < lit ? 'on' : '';
  }

  // Daily goal: today's saved study time against the target. It resets every day; nothing is kept about missed days.
  function renderGoal() {
    var today = dkey(new Date()), sec = sumSeconds(S.sessions.filter(function (s) { return sessionDay(s) === today; }));
    var goal = S.settings.goalMinutes * 60, frac = goal ? Math.min(1, sec / goal) : 1;
    $('goal-num').textContent = fmtDur(sec) || '0m';
    $('goal-of').textContent = 'of ' + fmtDur(goal) + (frac >= 1 ? ' · reached' : '');
    $('goal-bar').className = 'pix' + (frac >= 1 ? ' done' : '');
    pixBar($('goal-bar'), frac);
    side.goalFrac = frac;
    renderDayLine();
  }

  // Today's sessions on a 7am to 11pm timeline (the Minimal look shows it).
  function renderDayLine() {
    var box = $('day-line'); if (!box) { box = el('div', { id: 'day-line', class: 'dayline', role: 'img' }); $('goal-bar').after(box); box.after(el('div', { class: 'daylabels', 'aria-hidden': 'true' }, [el('span', { text: '7am' }), el('span', { text: '3pm' }), el('span', { text: '11pm' })])); }
    box.textContent = ''; var today = dkey(new Date()), START = 7, SPAN = 16, n = 0;
    S.sessions.forEach(function (x) {
      if (sessionDay(x) !== today) return;
      var end = new Date(x.at), st = new Date(end - x.seconds * 1000), h = st.getHours() + st.getMinutes() / 60, sj = byId(S.subjects, x.subjectId);
      var l = Math.max(0, Math.min(100, (h - START) / SPAN * 100)), w = Math.max(.8, x.seconds / 3600 / SPAN * 100); n++;
      box.appendChild(el('b', { style: 'left:' + l + '%;width:' + w + '%;background:var(--subj-' + ((sj ? sj.c || 0 : 0) % 6 + 1) + ')', title: (sj ? sj.name : 'Session') + ' · ' + fmtDur(x.seconds) }));
    });
    var now = new Date(), nh = now.getHours() + now.getMinutes() / 60;
    if (nh >= START && nh <= START + SPAN) box.appendChild(el('i', { class: 'nowmark', style: 'left:' + ((nh - START) / SPAN * 100) + '%' }));
    box.setAttribute('aria-label', n + (n === 1 ? ' session' : ' sessions') + ' today, shown on a timeline from 7am to 11pm');
  }
  // "Now studying": shown on every page except Study while a session is in progress.
  function renderNow(txt, frac) {
    renderBuddy(txt);
    var box = $('now'), show = hasProgress() && S.ui.view !== 'study' && !onBreak();
    box.hidden = !show; if (!show) return;
    var sj = byId(S.subjects, S.ui.subjectId);
    $('now-sub').textContent = (sj ? sj.name : 'No subject') + ' · ' + $('phase').textContent;
    $('now-time').textContent = txt;
    pixBar($('now-bar'), frac);
    box.classList.toggle('brk', T.mode === 'pomodoro' && T.phase !== 'focus');
  }

  // Topic garden: one flower per science. Height = average confidence; lit petals = share of topics rated Confident or better.
  var GARDEN = [['Biology', '#2ED6A0'], ['Chemistry', '#FFC24A'], ['Physics', '#79A9FF']];
  function gardenStats() {
    return GARDEN.map(function (g) {
      var n = 0, sum = 0, conf = 0;
      S.modules.forEach(function (m) { if (m.subject === g[0] && picked(g[0])) m.topics.forEach(function (t) { n++; sum += t.level; if (t.level >= 3) conf++; }); });
      return { name: g[0], col: g[1], n: n, avg: n ? sum / n : 0, conf: conf };
    });
  }
  function drawGarden(t) {
    var cv = $('garden'), g = fitCanvas(cv), c = g.c, T = 3, st = side.garden = gardenStats(), colW = g.w / 3, base = g.h - 8;
    for (var x = 0; x < g.w; x += T) { c.fillStyle = (x / T) % 2 ? '#5E3B28' : '#4A2F20'; c.fillRect(x, base, T, 8); }
    st.forEach(function (s, i) {
      var cx = Math.round(colW * (i + 0.5)), h = Math.round(3 + s.avg / 4 * 17), sway = Math.sin(t / 1100 + i * 1.7);
      for (var j = 0; j < h; j++) {
        var sx = cx + Math.round(sway * (j / h) * 2.5) * T;
        c.fillStyle = j % 2 ? '#2F9E6B' : '#237A52'; c.fillRect(sx, base - (j + 1) * T, T, T);
        if (j > 1 && j % 4 === 2) { c.fillStyle = '#3FBF86'; c.fillRect(sx + T * (j % 8 === 2 ? 1 : -2), base - (j + 1) * T, T * 2, T); }
      }
      var hx = cx + Math.round(sway * 2.5) * T, hy = base - (h + 1) * T, lit = s.n ? Math.round(8 * s.conf / s.n) : 0;
      var ring = [[0, -2], [1, -1], [2, 0], [1, 1], [0, 2], [-1, 1], [-2, 0], [-1, -1]];
      ring.forEach(function (p, k) {
        c.fillStyle = k < lit ? s.col : 'rgba(128, 140, 175, 0.28)';
        c.fillRect(hx + p[0] * T, hy + p[1] * T, T, T);
        if (k < lit) c.fillRect(hx + p[0] * T * 1.5, hy + p[1] * T * 1.5, T, T);
      });
      c.fillStyle = '#FFE9A8'; c.fillRect(hx, hy, T, T);
    });
  }

  // Sky behind the bonsai follows the real clock: night, dawn, day, sunset.
  var NIGHT = [[11, 18, 48], [27, 36, 71]], DAWN = [[43, 47, 94], [242, 169, 122]], DAY = [[79, 134, 240], [191, 224, 255]], DUSK = [[58, 42, 94], [255, 154, 90]];
  var SKY = [[0, NIGHT], [5, NIGHT], [6.5, DAWN], [9, DAY], [16, DAY], [18, DUSK], [20, NIGHT], [24, NIGHT]];
  function mix(a, b, u) { return [0, 1, 2].map(function (i) { return Math.round(a[i] + (b[i] - a[i]) * u); }); }
  function rgbStr(a) { return 'rgb(' + a.join(',') + ')'; }
  function skyAt(h) {
    for (var i = 0; i < SKY.length - 1; i++) if (h >= SKY[i][0] && h <= SKY[i + 1][0]) {
      var u = (h - SKY[i][0]) / (SKY[i + 1][0] - SKY[i][0]);
      return { top: mix(SKY[i][1][0], SKY[i + 1][1][0], u), bot: mix(SKY[i][1][1], SKY[i + 1][1][1], u) };
    }
    return { top: NIGHT[0], bot: NIGHT[1] };
  }
  function hourNow() {
    var m = /[?&]hour=(\d+(\.\d+)?)/.exec(location.search);   // ?hour=14 previews a time of day
    if (m) return Math.min(23.99, Number(m[1]));
    var d = new Date(); return d.getHours() + d.getMinutes() / 60;
  }
  function drawSky(c, w, h, T, t) {
    var hr = hourNow(), s = skyAt(hr), band = T * 3, n = Math.ceil(h / band), i, k;
    for (i = 0; i < n; i++) { c.fillStyle = rgbStr(mix(s.top, s.bot, n > 1 ? i / (n - 1) : 0)); c.fillRect(0, i * band, w, band + 1); }
    var dark = hr < 6 || hr >= 19.5;
    if (dark || hr < 7 || hr > 19) {                                        // stars at night, fading at the edges
      var r = rng(11), fade = dark ? 1 : hr < 7 ? 7 - hr : 19.5 - hr;
      for (k = 0; k < 22; k++) {
        var sx = Math.floor(r() * w / T) * T, sy = Math.floor(r() * h * 0.5 / T) * T, tw = 0.5 + 0.5 * Math.sin(t / 700 + k * 2.1);
        c.fillStyle = 'rgba(255, 244, 220,' + (Math.max(0, Math.min(1, fade)) * (0.25 + 0.6 * tw)).toFixed(2) + ')'; c.fillRect(sx, sy, T, T);
      }
    }
    var p, x, y;
    if (!dark) {                                                            // sun crosses the sky from 6:00 to 19:30
      p = (hr - 6) / 13.5; x = w * (0.1 + 0.8 * p); y = h * 0.58 - Math.sin(p * Math.PI) * h * 0.45;
      c.fillStyle = p < 0.1 || p > 0.9 ? '#FF9A5A' : '#FFD27A';
      for (var sy2 = -3; sy2 <= 3; sy2++) for (var sx2 = -3; sx2 <= 3; sx2++) if (sx2 * sx2 + sy2 * sy2 <= 10) c.fillRect(Math.round(x / T) * T + sx2 * T, Math.round(y / T) * T + sy2 * T, T, T);
    } else {                                                                // crescent moon from 19:30 to 6:00
      p = ((hr + 24 - 19.5) % 24) / 10.5; x = w * (0.1 + 0.8 * p); y = h * 0.52 - Math.sin(p * Math.PI) * h * 0.4;
      c.fillStyle = 'rgba(255, 228, 190, 0.85)';
      for (var my = -4; my <= 4; my++) for (var mx = -4; mx <= 4; mx++) if (mx * mx + my * my <= 17 && (mx - 2) * (mx - 2) + (my + 1) * (my + 1) > 12) c.fillRect(Math.round(x / T) * T + mx * T, Math.round(y / T) * T + my * T, T, T);
    }
    if (hr > 7.5 && hr < 18) {                                              // two slow clouds by day
      c.fillStyle = 'rgba(255, 255, 255, 0.7)';
      for (k = 0; k < 2; k++) {
        var cx = ((t / 90 + k * w * 0.55) % (w + 90)) - 60, cy = Math.round((h * (0.2 + k * 0.17)) / T) * T;
        c.fillRect(cx + T, cy, T * 6, T); c.fillRect(cx, cy + T, T * 8, T); c.fillRect(cx + T * 2, cy - T, T * 3, T);
      }
    }
  }

  // Orbit the moon blob (left sidebar): same clock-driven sky as the bonsai. Asleep at night; by day it blinks and hops with squash and stretch. A dot circles it.
  // The blob is drawn like the animals: shaded tiles (dark outline, highlight, shade), re-sampled every frame so it squashes and stretches in pixel steps.
  // While a focus session runs it walks to a spot and uses a prop that matches the subject (scroll for History, microscope for Biology, and so on).
  var blobCache = {}, bl = { x: null, from: 0, tx: 0, t0: 0, mode: 'idle', until: 0, dir: 1, arrive: 0 };
  function ease(u) { u = Math.max(0, Math.min(1, u)); return u * u * (3 - 2 * u); }
  function hexRgb(s) { var m = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(s); if (m) return [1, 2, 3].map(function (i) { return parseInt(m[i], 16); }); m = /(\d+)\D+(\d+)\D+(\d+)/.exec(s); return m ? [+m[1], +m[2], +m[3]] : [110, 155, 255]; }
  function blobShape(tw, th, flip) {   // a rounded dome, lit from the top left, shaded in 5 steps with a little noise (same look as the bonsai)
    var key = tw + 'x' + th + (flip ? 'f' : ''), sh = blobCache[key];
    if (sh) return sh;
    function inside(x, y) { var u = (x + 0.5) / tw * 2 - 1, v = (y + 0.5) / th * 2 - 1; return Math.pow(Math.abs(u), 2.3) + Math.pow(Math.abs(v), v > 0 ? 3 : 2) <= 1; }
    function noise(x, y) { var n = Math.sin(x * 12.9898 + y * 78.233) * 43758.5453; return n - Math.floor(n); }
    var craters = [[-0.38, -0.25, 0.2], [0.32, 0.18, 0.15], [-0.08, 0.5, 0.11]], g = [];
    for (var y = 0; y < th; y++) { g.push([]); for (var x = 0; x < tw; x++) {
      if (!inside(x, y)) { g[y].push(-1); continue; }
      var u = (x + 0.5) / tw * 2 - 1, v = (y + 0.5) / th * 2 - 1, fu = flip ? -u : u, rim = !(inside(x + 1, y) && inside(x, y + 1)) ? -0.3 : 0;
      var lv = Math.round((0.6 - 0.3 * fu - 0.38 * v + rim + (noise(x, y) - 0.5) * 0.3) * 4);
      craters.forEach(function (k) { var dx = fu - k[0], dy = v - k[1]; if (dx * dx + dy * dy < k[2] * k[2]) lv -= 1; });
      if (fu < -0.3 && v < -0.45 && !(inside(x - 1, y) && inside(x, y - 1))) lv = 4;
      g[y].push(Math.max(0, Math.min(4, lv)));
    } }
    return (blobCache[key] = { g: g, tw: tw, th: th, ex: [Math.round(tw * 0.3), Math.round(tw * 0.7) - 1], ey: Math.round(th * 0.42) });
  }
  function totalHrs(t) { if (!bl.hc || t - bl.hc > 2000) { var m = /[?&]outfit=(\d+)/.exec(location.search); bl.hrs = m ? +m[1] : totalHours(); bl.hc = t; } return bl.hrs; }   // outfits unlock with total study hours; ?outfit=100 previews
  function drawOutfit(c, hrs, cx, py, BT, dir, tw, th, t) {   // hat: sprout 5h, cap 20h, crown 100h; scarf 50h
    function o(x, y, w, h, col) { c.fillStyle = col; c.fillRect(Math.round(cx + (dir > 0 ? x : -x - w) * BT), Math.round(py + y * BT), Math.round(w * BT), Math.round(h * BT)); }
    var sway = Math.round(Math.sin(t / 600));
    if (hrs >= 50) { var sy = Math.round(th * 0.6), sw = tw - 5; o(-sw / 2, sy, sw, 2, '#E8A33D'); o(-sw / 2, sy + 1, sw, 1, '#C9822B'); o(sw / 2 - 3, sy + 2, 2, 2, '#E8A33D'); o(sw / 2 - 3, sy + 3, 2, sway > 0 ? 2 : 1, '#C9822B'); }
    if (hrs >= 100) { o(-3, -2, 6, 2, '#F2C14E'); o(-3, -3, 1, 1, '#F2C14E'); o(-0.5, -3, 1, 1, '#F2C14E'); o(2, -3, 1, 1, '#F2C14E'); o(-3, -1, 6, 1, '#D9A02E'); o(-0.5, -1.5, 1, 1, '#E0524F'); }
    else if (hrs >= 20) { o(-2, -1, 4, 1, '#E0524F'); o(-4, 0, 8, 2, '#E0524F'); o(-4, 1, 8, 1, '#B83B38'); o(3, 1, 3, 1, '#B83B38'); }
    else if (hrs >= 5) { o(-0.5, -2, 1, 2, '#3F7A2E'); o(-2.5 + sway * 0.5, -3, 2, 1, '#6FAE45'); o(0.5 - sway * 0.5, -3.5, 2, 1, '#8CCB5E'); }
  }
  function studyProp() {   // which prop the blob uses right now: only while a focus session is running
    var m = /[?&]study=(\w+)/.exec(location.search); if (m) return m[1];   // ?study=history previews a prop
    if (!T.running || !isFocus()) return '';
    var sj = byId(S.subjects, S.ui.subjectId), n = sj ? sj.name.toLowerCase() : '';
    return /histor/.test(n) ? 'history' : /biolog/.test(n) ? 'biology' : /chem/.test(n) ? 'chemistry' : /phys/.test(n) ? 'physics' : /math/.test(n) ? 'maths' :
      /italian|french|german|spanish|language/.test(n) && !/english/.test(n) ? 'languages' : /english|literature/.test(n) ? 'english' : /comput/.test(n) ? 'computing' : /design|tech/.test(n) ? 'dt' : 'english';
  }
  function drawProp(c, key, ox, ground, S, t) {   // ox = centre x of the prop, ground = y of the floor
    function px(x, y, col, w, hh) { c.fillStyle = col; c.fillRect(Math.round(ox + x * S), Math.round(y), Math.round((w || 1) * S), Math.round((hh || 1) * S)); }
    function grid(rows, map, x0, y0) { rows.forEach(function (r, y) { for (var x = 0; x < r.length; x++) if (map[r.charAt(x)]) px(x0 + x, y0 + y * S, map[r.charAt(x)]); }); }
    var bob = Math.sin(t / 500) * 2, k, i;
    if (key === 'history') {                                                    // a scroll that rolls open and shut
      var L = 3 + Math.round(3 * (0.5 + 0.5 * Math.sin(t / 1500))), yb = ground - 3 * S + bob, yt = yb - (L + 1) * S;
      px(-3.5, yt, '#C9964A', 7, 1); px(-3.5, yt, '#8A5A2B'); px(2.5, yt, '#8A5A2B'); px(-3.5, yb, '#C9964A', 7, 1); px(-3.5, yb, '#8A5A2B'); px(2.5, yb, '#8A5A2B');
      px(-2.5, yt + S, '#F2E2B8', 5, L);
      for (k = 0; k < L; k += 2) px(-2, yt + (k + 1.4) * S, '#9A7B4F', 2 + ((k * 7) % 3), 0.35);
    } else if (key === 'biology') {                                             // a microscope, with the cells it sees in a bubble
      grid(['..ggg....', '..gdg....', '..ddd....', '..gdg..d.', '..ddd.dd.', '..gdgdd..', '.lllll...', '..ddd....', 'ddddddddd'], { g: '#C8CEDC', d: '#7C869E', l: '#79B8FF' }, -4.5, ground - 9 * S);
      var cx = ox + 1 * S, cy = ground - 15 * S + bob;
      for (var dy = -4; dy <= 4; dy++) for (var dx = -4; dx <= 4; dx++) { var d = Math.sqrt(dx * dx + dy * dy); if (d <= 4.2) { c.fillStyle = d > 3.3 ? '#CFE8FF' : 'rgba(8,26,44,0.7)'; c.fillRect(Math.round(cx + dx * 4), Math.round(cy + dy * 4), 4, 4); } }
      for (i = 0; i < 3; i++) { var qx = cx + Math.cos(t / 520 + i * 2.1) * 9, qy = cy + Math.sin(t / 430 + i * 3.3) * 8; c.fillStyle = '#7CFFB2'; c.fillRect(Math.round(qx - 3), Math.round(qy - 3), 6, 6); c.fillStyle = '#1F8F5E'; c.fillRect(Math.round(qx - 1), Math.round(qy - 1), 2, 2); }
      c.fillStyle = '#CFE8FF'; c.fillRect(Math.round(ox + 0.5 * S), Math.round(ground - 10.5 * S), 3, 3); c.fillRect(Math.round(ox + 0.9 * S), Math.round(ground - 12 * S), 4, 4);
    } else if (key === 'chemistry') {                                           // a flask with colour-changing liquid and bubbles
      var liq = 'hsl(' + Math.round(200 + 90 * Math.sin(t / 2200)) + ',80%,62%)';
      grid(['..g.g..', '..g.g..', '..g.g..', '.g...g.', 'g.....g', 'g.....g', 'ggggggg'], { g: '#6F8CB3' }, -3.5, ground - 7 * S);
      px(-1.5, ground - 3 * S, liq, 3, 1); px(-2.5, ground - 2 * S, liq, 5, 1); px(-2.5, ground - 2 * S, liq, 5, 1);
      for (i = 0; i < 4; i++) { var u = ((t / 1600) + i / 4) % 1; c.globalAlpha = 1 - u; c.fillStyle = liq; c.fillRect(Math.round(ox + (-1 + i * 0.7) * S + Math.sin(u * 8 + i) * 3), Math.round(ground - 4 * S - u * 4 * S), 3, 3); }
      c.globalAlpha = 1;
    } else if (key === 'physics') {                                             // an atom
      var ay = ground - 8 * S + bob;
      for (i = 0; i < 3; i++) {
        var an = i * Math.PI / 3, ca = Math.cos(an), sa = Math.sin(an);
        for (k = 0; k < 20; k++) { var p = k / 20 * 6.283, ex = Math.cos(p) * 3.6 * S, ey = Math.sin(p) * 1.3 * S; c.fillStyle = 'rgba(63,182,240,0.45)'; c.fillRect(Math.round(ox + ex * ca - ey * sa), Math.round(ay + ex * sa + ey * ca), 2, 2); }
        var q = t / 600 + i * 2.1, exx = Math.cos(q) * 3.6 * S, eyy = Math.sin(q) * 1.3 * S; c.fillStyle = '#3FB6F0'; c.fillRect(Math.round(ox + exx * ca - eyy * sa - 2), Math.round(ay + exx * sa + eyy * ca - 2), 5, 5);
      }
      c.fillStyle = '#FF8A5C'; c.fillRect(Math.round(ox - S * 0.8), Math.round(ay - S * 0.8), Math.round(S * 1.6), Math.round(S * 1.6)); c.fillStyle = '#FFD27A'; c.fillRect(Math.round(ox - S * 0.4), Math.round(ay - S * 0.5), Math.round(S * 0.6), Math.round(S * 0.6));
    } else if (key === 'maths') {                                               // a calculator with flickering digits
      px(-3.5, ground - 8 * S, '#3A4256', 7, 8); px(-2.5, ground - 7 * S, '#9CE8B4', 5, 2);
      for (i = 0; i < 4; i++) if (Math.sin(Math.floor(t / 280) * 7.3 + i * 4.1) > -0.2) px(-2.2 + i * 1.2, ground - 6.6 * S, '#1F4A30', 0.8, 1.2);
      var press = Math.floor(t / 450) % 6;
      for (i = 0; i < 6; i++) px(-2.5 + (i % 3) * 2, ground - (4 - Math.floor(i / 3) * 2) * S, i === press ? '#FFD27A' : '#8A93A8', 1, 1);
    } else if (key === 'languages') {                                           // a speech bubble that is "talking"
      var by = ground - 10 * S + bob;
      px(-4.5, by, '#F4F0E6', 9, 5); px(-3.5, by - 0 * S, '#F4F0E6'); px(-3.5, by + 5 * S, '#F4F0E6', 1, 1); px(-4.5, by + 6 * S, '#F4F0E6', 1, 1);
      for (i = 0; i < 3; i++) { var on = Math.sin(t / 260 - i * 0.9) > 0; px(-2 + i * 1.6, by + (on ? 1.8 : 2.3) * S, on ? '#3A4256' : '#8A93A8', 1, 1); }
    } else if (key === 'computing') {                                           // a laptop with typing lines
      px(-4.5, ground - 6 * S, '#2A3142', 9, 5); px(-3.5, ground - 5 * S, '#0E1A2B', 7, 3); px(-5.5, ground - S, '#8A93A8', 11, 1);
      for (i = 0; i < 3; i++) px(-3, ground - (4.4 - i) * S, '#7CFFB2', 1 + (Math.floor(t / 220) + i * 3) % 5, 0.5);
      if (Math.floor(t / 400) % 2) px(-3 + 1 + (Math.floor(t / 220) + 6) % 5, ground - 2.4 * S, '#FFFFFF', 0.5, 0.7);
    } else if (key === 'dt') {                                                  // a turning gear
      var gy = ground - 5 * S + bob, rot = t / 900;
      for (k = 0; k < 8; k++) { var ga = rot + k * Math.PI / 4; c.fillStyle = '#B8C0D6'; c.fillRect(Math.round(ox + Math.cos(ga) * 3.5 * S - S * 0.6), Math.round(gy + Math.sin(ga) * 3.5 * S - S * 0.6), Math.round(S * 1.2), Math.round(S * 1.2)); }
      for (var yy = -3; yy <= 3; yy++) for (var xx = -3; xx <= 3; xx++) { var dd = Math.sqrt(xx * xx + yy * yy); if (dd <= 3 && dd > 1.2) { c.fillStyle = '#B8C0D6'; c.fillRect(Math.round(ox + xx * S - S / 2), Math.round(gy + yy * S - S / 2), S, S); } }
    } else {                                                                    // english and everything else: an open book with turning pages
      grid(['.........', 'wwwww.wwwww', 'wwwww.wwwww', 'wwwww.wwwww', 'bbbbbbbbbbb'].map(function (r) { return r; }), { w: '#F4F0E6', b: '#7A4A2B' }, -5.5, ground - 5 * S);
      for (i = 0; i < 2; i++) for (k = 0; k < 2; k++) px(-4.5 + i * 6, ground - (3.7 - k * 1.2) * S, '#9AA3B5', 3 - k, 0.35);
      var f = (t % 2800) / 2800; if (f < 0.4) { var col = Math.round(5 - 10 * (f / 0.4)); px(col, ground - 5.6 * S, '#FFFFFF', 1, 3.8); }
    }
  }
  function drawBlob(t) {
    var cv = $('blob'), g = fitCanvas(cv), c = g.c, T2 = 4, hr = hourNow(), prop = studyProp(), night = hr < 6.5 || hr >= 20, asleep = night && !prop, S2 = Math.max(4, Math.min(7, Math.floor(g.h / 20)));
    var BT = 4, ground = g.h - 22, acc = hexRgb(side.colours.accent || '#6E9BFF'), margin = 7 * S2, spot = g.w * 0.34;
    var pal = [rgbStr(mix(acc, [0, 0, 0], 0.5)), rgbStr(mix(acc, [0, 0, 0], 0.27)), rgbStr(acc), rgbStr(mix(acc, [255, 255, 255], 0.3)), rgbStr(mix(acc, [255, 255, 255], 0.62))];
    drawSky(c, g.w, g.h, T2, t);
    c.fillStyle = '#2B1D16'; c.fillRect(0, ground, g.w, g.h); c.fillStyle = side.colours.line; c.fillRect(0, ground, g.w, 1);
    for (var gx = 0; gx < g.w; gx += 9) { c.fillStyle = '#3B5E2A'; c.fillRect(gx + ((gx * 7) % 5), ground - 2, 2, 2); c.fillRect(gx + 1 + ((gx * 5) % 4), ground - 3, 1, 1); }   // grass tufts
    if (bl.x === null || bl.x > g.w - margin || bl.x < margin) { bl.x = prop ? spot : g.w / 2; bl.mode = 'idle'; bl.until = t + 1200; }
    var lift = 0, sx = 1, sy = 1, air = false;
    if (asleep) { bl.mode = 'idle'; bl.until = t + 1500; var br = Math.sin(t / 1300); sy = 1 + br * 0.05; sx = 1 - br * 0.03; }       // asleep: slow breathing
    else if (bl.mode === 'idle') {
      var bob = Math.sin(t / (prop ? 700 : 420)); sy = 1 + bob * 0.04; sx = 1 - bob * 0.03;
      if (prop) {
        if (Math.abs(bl.x - spot) > 4 && t >= bl.until) { bl.from = bl.x; bl.tx = spot; bl.dir = spot > bl.x ? 1 : -1; bl.t0 = t; bl.mode = 'hop'; }     // walk to the study spot
        else if (Math.abs(bl.x - spot) <= 4) { bl.dir = 1; if (!bl.arrive) bl.arrive = t; }
      } else {
        bl.arrive = 0;
        if (t >= bl.until) {                                                                                                     // plan the next hop
          var tx = bl.x + (Math.random() - 0.5) * g.w * 0.8; tx = Math.max(margin, Math.min(g.w - margin, tx));
          if (Math.abs(tx - bl.x) < 24) tx = Math.max(margin, Math.min(g.w - margin, bl.x + (bl.x > g.w / 2 ? -1 : 1) * 40));
          bl.from = bl.x; bl.tx = tx; bl.dir = tx > bl.x ? 1 : -1; bl.t0 = t; bl.mode = 'hop';
        }
      }
    }
    if (bl.mode === 'hop' && !asleep) {
      var u = (t - bl.t0) / 780;
      if (u >= 1) { bl.x = bl.tx; bl.mode = 'idle'; bl.until = t + 1000 + Math.random() * 2200; }
      else if (u < 0.2) { var d = ease(u / 0.2); sy = 1 - 0.2 * d; sx = 1 + 0.14 * d; }                                         // crouch
      else if (u < 0.82) { var j = (u - 0.2) / 0.62; air = true; lift = Math.sin(j * Math.PI) * g.h * 0.2; sy = 1 + 0.14 * Math.sin(j * Math.PI); sx = 1 - 0.1 * Math.sin(j * Math.PI); bl.x = bl.from + (bl.tx - bl.from) * ease(j); }
      else { var l = 1 - ease((u - 0.82) / 0.18); sy = 1 - 0.18 * l; sx = 1 + 0.12 * l; bl.x = bl.tx; }                              // land
    }
    var studying = prop && bl.mode === 'idle' && Math.abs(bl.x - spot) <= 4;
    if (studying) {                                                                                                              // a little nod while it studies
      var nod = Math.max(0, Math.sin(t / 900)); sy *= 1 - 0.05 * nod; sx *= 1 + 0.03 * nod;
      c.globalAlpha = ease((t - bl.arrive) / 500); drawProp(c, prop, spot + 7.5 * S2, ground, S2, t); c.globalAlpha = 1;
    }
    var tw = Math.max(10, Math.round(16 * sx)), th = Math.max(9, Math.round(15 * sy)), sp = blobShape(tw, th, bl.dir < 0), px = Math.round(bl.x - tw * BT / 2), py = Math.round(ground - lift - th * BT);
    var shw = Math.max(0.4, 1 - lift / (g.h * 0.35)); c.fillStyle = 'rgba(0,0,0,0.28)'; c.fillRect(Math.round(bl.x - 7 * BT * shw), ground - 2, Math.round(14 * BT * shw), 3);
    for (var y = 0; y < sp.th; y++) for (var x = 0; x < sp.tw; x++) { var lv = sp.g[y][x]; if (lv < 0) continue; c.fillStyle = pal[lv]; c.fillRect(px + x * BT, py + y * BT, BT, BT); }
    var cyc = (t % 3400) / 3400, shut = asleep || (cyc < 0.045), look = asleep ? 0 : studying ? 1 : bl.dir * (air ? 1 : 0), ey2 = py + sp.ey * BT;     // eyes: closed asleep, quick blink, look at the prop
    c.fillStyle = '#0B1020';
    sp.ex.forEach(function (ex) { var ex2 = px + (ex + look) * BT; if (shut) c.fillRect(ex2 - 2, ey2 + BT, BT + 4, 2); else c.fillRect(ex2, ey2, BT, BT * 2); });
    if (!asleep) { c.fillStyle = 'rgba(255,140,170,0.6)'; c.fillRect(px + (sp.ex[0] - 2 + look) * BT, ey2 + BT * 2, BT * 2, BT); c.fillRect(px + (sp.ex[1] + 1 + look) * BT, ey2 + BT * 2, BT * 2, BT); }   // cheeks
    drawOutfit(c, totalHrs(t), px + tw * BT / 2, py, BT, bl.dir, tw, th, t);
    var a = t / 1500, mx = bl.x, my = py + th * BT * 0.42;
    for (var k = 3; k >= 0; k--) {                                                                                               // the orbiting dot, with a short fading trail
      var ak = a - k * 0.18, ox = mx + Math.cos(ak) * 6.5 * S2, oy = my + Math.sin(ak) * 2.5 * S2, back = Math.sin(ak) < 0, sz = (back ? 3 : 4) - (k > 1 ? 1 : 0);
      c.globalAlpha = (back ? 0.45 : 1) * (1 - k * 0.22); c.fillStyle = pal[4]; c.fillRect(Math.round(ox - sz / 2), Math.round(oy - sz / 2), sz, sz);
    }
    c.globalAlpha = 1;
    if (asleep) for (var z = 0; z < 3; z++) {                                                                                     // floating z's
      var q = ((t / 3200) + z / 3) % 1; c.globalAlpha = Math.sin(q * Math.PI) * 0.9; c.fillStyle = '#FFF4DC';
      var zs = 3 + z * 1.5; c.fillRect(Math.round(bl.x + 3 * S2 + q * 16 + Math.sin(q * 9) * 2), Math.round(py - 4 - q * 34), zs, zs);
    }
    c.globalAlpha = 1;
  }
  function blobFrame(t) {
    requestAnimationFrame(blobFrame);
    if (document.hidden || !$('blob').offsetParent) return;
    drawBlob(t);
  }
  function drawSide(t, move) { if (isMin()) return; drawTank(t, move); drawTree(t, move); drawGarden(t); drawZoo(t); if (!$('buddy').hidden) drawBuddy(t); }
  function sideFrame(t) {
    requestAnimationFrame(sideFrame);
    if (document.hidden || !$('side').offsetParent) return;
    drawSide(t, true);
  }
  $('tank').addEventListener('mousemove', function (e) {
    var r = $('tank').getBoundingClientRect(), x = e.clientX - r.left, y = e.clientY - r.top, hit = null;
    Object.keys(side.fish).forEach(function (id) { var b = side.fish[id].box; if (b && x >= b.x && x <= b.x + b.w && y >= b.y && y <= b.y + b.h) hit = side.fish[id]; });
    if (hit) showTip(hit.label, e.clientX, e.clientY); else hideTip();
  });
  $('tank').addEventListener('mouseleave', hideTip);
  $('garden').addEventListener('mousemove', function (e) {
    var r = $('garden').getBoundingClientRect(), i = Math.min(2, Math.max(0, Math.floor((e.clientX - r.left) / r.width * 3))), s = side.garden[i];
    if (s) showTip(s.name + ' · average ' + s.avg.toFixed(1) + ' of 4 · ' + s.conf + ' of ' + s.n + ' topics confident', e.clientX, e.clientY);
  });
  $('garden').addEventListener('mouseleave', hideTip);
  $('now').addEventListener('click', function () { setView('study'); });
  $('nx-start').addEventListener('click', function () { setView('study'); if (!T.running) { start(); } renderUpNext(); });
  window.addEventListener('resize', function () { if (reduceMotion) drawSide(0); });

  function renderAll() { renderTimer(); renderToday(); renderTasks(); renderStats(); renderTopics(); renderGrades(); renderSide(); if (S.ui.view === 'plan') renderPlan(); }

  /* ---------- events ---------- */
  Array.prototype.forEach.call(document.querySelectorAll('[data-view]'), function (b) {
    b.addEventListener('click', function () { setView(b.getAttribute('data-view')); });
  });
  $('critter-pick').addEventListener('change', function () { S.ui.animals = $('critter-pick').value; applyCritters(); persist(); });
  $('collapse').addEventListener('click', function () { S.ui.collapsed = S.ui.collapsed === '1' ? '0' : '1'; applySidebar(); persist(); });
  $('due-go').addEventListener('click', function () { S.ui.topicFilter = 'attention'; setView('topics'); });
  Array.prototype.forEach.call($('look-seg').children, function (b) {
    b.addEventListener('click', function () { S.ui.look = b.getAttribute('data-lk'); applyTheme(); applyCritters(); persist(); renderSettings(); renderSide(); if (!isMin()) drawSide(0); });
  });
  Array.prototype.forEach.call($('theme-seg').children, function (b) {
    b.addEventListener('click', function () { S.ui.theme = b.getAttribute('data-th'); applyTheme(); persist(); renderSettings(); renderSide(); });
  });

  ['pomodoro', 'timer', 'stopwatch'].forEach(function (m) { $('mode-' + m).addEventListener('click', function () { setMode(m); }); });
  $('b-start').addEventListener('click', function () { if (T.running) pause(); else start(); });
  $('b-save').addEventListener('click', finishAndSave);
  $('b-reset').addEventListener('click', resetClicked);
  $('t-subject').addEventListener('change', function (e) { S.ui.subjectId = e.target.value; persist(); });
  $('t-activity').addEventListener('change', function (e) { S.ui.activityId = e.target.value; persist(); });
  $('t-minutes').addEventListener('change', function (e) {
    var v = Math.min(600, Math.max(1, Math.round(Number(e.target.value) || S.settings.timerMinutes)));
    S.settings.timerMinutes = v; e.target.value = v;
    if (T.mode === 'timer' && !hasProgress()) T.targetSec = targetFor('timer', 'focus');
    persist(); updateClock();
  });
  [15, 30, 45, 60].forEach(function (m) {
    var b = el('button', { type: 'button', class: 'btn', text: m + ' min' });
    b.addEventListener('click', function () {
      if (hasProgress()) return;
      S.settings.timerMinutes = m; $('t-minutes').value = m; T.targetSec = targetFor('timer', 'focus');
      persist(); updateClock();
    });
    $('presets').appendChild(b);
  });

  /* colour themes and keyboard shortcuts */
  function setPalette(p) { S.ui.palette = p; applyTheme(); persist(); renderSettings(); renderSide(); }
  PALETTES.forEach(function (p) {
    var b = el('button', { type: 'button', class: 'swatch', 'data-pal': p[0], 'aria-pressed': 'false' }, [el('i', { style: 'background:' + p[2] }), p[1]]);
    b.addEventListener('click', function () { setPalette(p[0]); });
    $('pal-seg').appendChild(b);
  });
  function openKeys() { var d = $('keys-sheet'); if (d.showModal && !d.open) d.showModal(); }
  $('keys-open').addEventListener('click', openKeys);
  $('nav-keys').addEventListener('click', openKeys);
  $('keys-close').addEventListener('click', function () { $('keys-sheet').close(); });
  document.addEventListener('keydown', function (e) {
    if (e.ctrlKey || e.metaKey || e.altKey || e.defaultPrevented) return;
    var t = e.target, tag = t && t.tagName, k = e.key;
    if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || (t && t.isContentEditable)) return;
    if (document.querySelector('dialog[open]')) return;                    // dialogs close themselves with Esc
    if (k === ' ') { if (tag === 'BUTTON' || tag === 'A') return; e.preventDefault(); if (T.running) pause(); else start(); return; }
    var views = ['study', 'tasks', 'topics', 'plan', 'orbit', 'grades', 'stats', 'settings'], n = Number(k);
    if (n >= 1 && n <= 8 && k.length === 1) { setView(views[n - 1]); return; }
    if (k === 'n' || k === 'N' || k === '/') { e.preventDefault(); setView('tasks'); $('task-text').focus(); return; }
    if (k === 'p' || k === 'P') { var i = PALETTES.map(function (x) { return x[0]; }).indexOf(S.ui.palette); setPalette(PALETTES[(i + 1) % PALETTES.length][0]); return; }
    if (k === 'd' || k === 'D') {
      var a = document.documentElement.getAttribute('data-theme');
      var dark = a ? a === 'dark' : window.matchMedia('(prefers-color-scheme: dark)').matches;
      S.ui.theme = dark ? 'light' : 'dark'; applyTheme(); persist(); renderSettings(); renderSide(); return;
    }
    if (k === '?') openKeys();
  });

  /* tasks */
  Array.prototype.forEach.call($('task-seg').children, function (b) {
    b.addEventListener('click', function () { S.ui.taskList = b.getAttribute('data-tl'); persist(); renderTasks(); });
  });
  var taskText = $('task-text');
  taskText.addEventListener('input', function () { $('task-add').disabled = !taskText.value.trim(); });
  $('task-form').addEventListener('submit', function (e) {
    e.preventDefault();
    var text = taskText.value.trim(); if (!text) return;
    S[listKey()].push({ id: uid(), text: text, done: false, subjectId: listKey() === 'tasks' ? $('task-subject').value : '', createdAt: new Date().toISOString() });
    taskText.value = ''; $('task-add').disabled = true; persist(); renderTasks();
  });
  $('clear-done').addEventListener('click', function () {
    var key = listKey(), removed = S[key].filter(function (t) { return t.done; });
    S[key] = S[key].filter(function (t) { return !t.done; }); persist(); renderTasks();
    toast(removed.length + (removed.length === 1 ? ' task' : ' tasks') + ' cleared.', function () { S[key] = S[key].concat(removed); persist(); renderTasks(); });
  });

  /* topics */
  Array.prototype.forEach.call($('topic-subjects').children, function (b) {
    b.addEventListener('click', function () { S.ui.topicSubject = b.getAttribute('data-ts'); persist(); renderTopics(); });
  });
  Array.prototype.forEach.call($('topic-filter').children, function (b) {
    b.addEventListener('click', function () { S.ui.topicFilter = b.getAttribute('data-tf'); persist(); renderTopics(); });
  });
  $('topic-edit').addEventListener('click', function () { editMode = !editMode; renderTopics(); });
  $('topic-choose').addEventListener('click', function () { setView('settings'); $('sub-list').scrollIntoView(); });
  $('topics-reset').addEventListener('click', function () {
    confirmSheet('Reset all topics?', 'This clears every rating and revision date and restores the default lists.', 'Reset topics', function () {
      S.modules = seedModules(); persist(); renderTopics(); renderToday(); toast('Topics reset to the default lists.');
    });
  });

  /* stats */
  function shiftWeek(n) {
    ui.day = dkey(addDays(parseKey(ui.day), n * 7));
    if (ui.day > dkey(new Date())) ui.day = dkey(new Date());
    $('m-date').value = ''; renderStats();
  }
  $('wk-prev').addEventListener('click', function () { shiftWeek(-1); });
  $('wk-next').addEventListener('click', function () { shiftWeek(1); });
  $('wk-now').addEventListener('click', function () { ui.day = dkey(new Date()); $('m-date').value = ''; renderStats(); });
  $('manual-form').addEventListener('submit', function (e) {
    e.preventDefault();
    var sj = byId(S.subjects, $('m-subject').value), ac = byId(S.activities, $('m-activity').value);
    var mins = Math.round(Number($('m-min').value)), dv = $('m-date').value;
    if (!sj || !ac) { toast('Pick a subject and an activity for the session.'); pulse($(sj ? 'm-activity' : 'm-subject'), 'nope'); return; }
    if (!(mins >= 1) || !dv) { toast('Enter a date and a number of minutes.'); pulse($(dv ? 'm-min' : 'm-date'), 'nope'); return; }
    var d = parseKey(dv); d.setHours(12, 0, 0, 0);
    S.sessions.push({ id: uid(), subjectId: sj.id, activityId: ac.id, at: d.toISOString(), seconds: mins * 60, mode: 'manual' });
    ui.day = dv; persist(); renderAll();
    toast('Added ' + fmtDur(mins * 60) + ' of ' + sj.name + '.');
  });

  /* settings */
  (function () { var s = $('sub-board'); s.textContent = ''; BOARDS.forEach(function (b) { s.appendChild(el('option', { value: b, text: b || 'No exam board' })); }); })();
  $('sub-form').addEventListener('submit', function (e) {
    e.preventDefault();
    var n = $('sub-name').value.trim(); if (!n) return;
    S.subjects.push({ id: uid(), name: n, c: S.settings.colourSeq % 6, board: $('sub-board').value });
    S.settings.colourSeq++;
    $('sub-name').value = ''; persist(); afterListChange();
  });
  $('act-form').addEventListener('submit', function (e) {
    e.preventDefault();
    var n = $('act-name').value.trim(); if (!n) return;
    S.activities.push({ id: uid(), name: n });
    $('act-name').value = ''; persist(); afterListChange();
  });
  [['p-focus', 'focus', 1, 180], ['p-short', 'short', 1, 60], ['p-long', 'long', 1, 120], ['p-every', 'every', 2, 12], ['p-stale', 'staleDays', 1, 90], ['p-goal', 'goalMinutes', 5, 600]].forEach(function (c) {
    $(c[0]).addEventListener('change', function (e) {
      var v = Math.min(c[3], Math.max(c[2], Math.round(Number(e.target.value) || S.settings[c[1]])));
      S.settings[c[1]] = v; e.target.value = v;
      if (T.mode === 'pomodoro' && !hasProgress()) T.targetSec = targetFor('pomodoro', T.phase);
      persist(); renderTimer(); updateClock(); renderTopics(); renderToday();
    });
  });

  /* backup */
  $('export').addEventListener('click', function () {
    var data = { subjects: S.subjects, activities: S.activities, tasks: S.tasks, chores: S.chores, grades: S.grades, targets: S.targets, sessions: S.sessions, modules: S.modules, plan: S.plan, habits: S.habits, settings: S.settings };
    try {
      var blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' });
      var a = document.createElement('a');
      a.href = URL.createObjectURL(blob); a.download = 'study-log-backup-' + dkey(new Date()) + '.json';
      document.body.appendChild(a); a.click(); a.remove();
      toast('Backup downloaded.');
    } catch (e) { toast('This browser could not create the backup file.'); }
  });
  $('import-file').addEventListener('change', function (e) {
    var f = e.target.files && e.target.files[0]; if (!f) return;
    var r = new FileReader();
    r.onload = function () {
      try {
        var d = JSON.parse(r.result);
        var ok = d && Array.isArray(d.subjects) && Array.isArray(d.activities) && Array.isArray(d.tasks) && Array.isArray(d.sessions) &&
          d.sessions.every(function (s) { return s && typeof s.id === 'string' && typeof s.at === 'string' && typeof s.seconds === 'number'; }) &&
          (!d.modules || (Array.isArray(d.modules) && d.modules.every(function (m) { return m && Array.isArray(m.topics); })));
        if (!ok) throw new Error('shape');
        S.subjects = d.subjects; S.activities = d.activities; S.tasks = d.tasks; S.chores = Array.isArray(d.chores) ? d.chores : []; S.grades = Array.isArray(d.grades) ? d.grades : [];
        S.targets = d.targets && typeof d.targets === 'object' && !Array.isArray(d.targets) ? d.targets : {}; S.sessions = d.sessions; S.plan = Array.isArray(d.plan) ? d.plan : []; S.habits = Array.isArray(d.habits) ? d.habits : [];
        if (d.modules) S.modules = d.modules;
        if (d.settings) Object.keys(S.settings).forEach(function (k) { if (typeof d.settings[k] === 'number') S.settings[k] = d.settings[k]; });
        normalise(S);
        persist(); fillSelects(); renderAll(); renderSettings();
        toast('Backup restored: ' + d.sessions.length + ' sessions and ' + d.tasks.length + ' tasks.');
      } catch (err) { toast('That file is not an Orbit backup.'); }
      e.target.value = '';
    };
    r.readAsText(f);
  });

  /* ---------- first-run setup guide (optional; Settings > Run setup again) ---------- */
  var setup = { step: 0, rows: [], auto: false, goal: '' };
  function setupDialog() { return $('setup'); }
  function findSubject(name) { var n = name.toLowerCase(); for (var i = 0; i < S.subjects.length; i++) if (S.subjects[i].name.toLowerCase() === n) return S.subjects[i]; return null; }
  function hasData(s) {
    return S.sessions.some(function (x) { return x.subjectId === s.id; }) || S.grades.some(function (x) { return x.subjectId === s.id; }) || S.tasks.some(function (x) { return x.subjectId === s.id; });
  }
  function setupRows() {   // every default subject, then any custom ones already on the list
    var rows = [], seen = {};
    defaults().subjects.forEach(function (d) {
      var s = findSubject(d.name); seen[d.name.toLowerCase()] = 1;
      rows.push({ name: d.name, subj: s, on: !!s, board: s ? s.board || '' : d.board || '' });
    });
    S.subjects.forEach(function (s) {
      if (seen[s.name.toLowerCase()]) return;
      seen[s.name.toLowerCase()] = 1;
      rows.push({ name: s.name, subj: s, on: true, board: s.board || '' });
    });
    return rows;
  }
  function setupMsg(msg) { var m = $('setup-msg'); if (m) m.textContent = msg || ''; }
  function setupSubjectsStep(body) {
    body.appendChild(el('p', { class: 'note', text: 'Tick the subjects you take and pick each exam board. You can change this later in Settings.' }));
    var block = el('div', { class: 'block' });
    setup.rows.forEach(function (r, i) {
      var id = 'su-' + i, cb = el('input', { type: 'checkbox', id: id });
      cb.checked = r.on;
      var note = el('span', { class: 'sec', text: 'Has your data' });
      var showNote = function () { note.hidden = r.on || !r.subj || !hasData(r.subj); };
      showNote();
      cb.addEventListener('change', function () { r.on = cb.checked; showNote(); });
      var sel = boardSelect(r.board, 'Exam board for ' + r.name);
      sel.addEventListener('change', function () { r.board = sel.value; });
      block.appendChild(el('div', { class: 'row setup-row' }, [cb, el('label', { for: id }, [r.name, note]), sel]));
    });
    body.appendChild(block);
    var inp = el('input', { type: 'text', id: 'setup-new', maxlength: '60', autocomplete: 'off' });
    var form = el('form', { class: 'setup-add' }, [
      el('div', { class: 'field' }, [el('label', { class: 'label', for: 'setup-new', text: 'Add another subject' }), inp]),
      el('button', { type: 'submit', class: 'btn', text: 'Add' })
    ]);
    form.addEventListener('submit', function (e) {
      e.preventDefault();
      var n = inp.value.trim().replace(/\s+/g, ' ');
      if (!n) return;
      if (setup.rows.some(function (r) { return r.name.toLowerCase() === n.toLowerCase(); })) { setupMsg(n + ' is already in the list.'); return; }
      setup.rows.push({ name: n.slice(0, 60), subj: null, on: true, board: '' });
      setupMsg(''); renderSetup(); var f = $('setup-new'); if (f) f.focus();
    });
    body.appendChild(form);
    body.appendChild(el('p', { class: 'warn', id: 'setup-msg', role: 'status' }));
  }
  function setupTargetsStep(body) {
    body.appendChild(el('p', { class: 'note', text: 'Pick the grade you are aiming for in each subject, or leave it as No target. You can change these later in Grades.' }));
    if (!S.subjects.length) { body.appendChild(el('p', { class: 'empty', text: 'No subjects yet. Go back and tick some.' })); return; }
    var block = el('div', { class: 'block' });
    S.subjects.forEach(function (s, i) {
      var id = 'st-' + i, sel = el('select', { id: id, 'data-sid': s.id });
      var cur = Number(S.targets[s.id]) || 0, opts = [9, 8, 7, 6, 5, 4, 3];
      if (cur >= 1 && cur < 3) opts.push(cur);
      sel.appendChild(el('option', { value: '', text: 'No target' }));
      opts.forEach(function (g) { sel.appendChild(el('option', { value: String(g), text: 'Grade ' + g })); });
      sel.value = cur ? String(cur) : '';
      block.appendChild(el('div', { class: 'row setup-row tgt' }, [el('label', { for: id, text: subjectLabel(s) }), sel]));
    });
    body.appendChild(block);
  }
  function setupGoalStep(body) {
    body.appendChild(el('p', { class: 'note', text: 'How many minutes a day do you want to study? Today shows how close you are. Pick anything from 5 to 600.' }));
    var inp = el('input', { type: 'number', id: 'setup-goal', min: '5', max: '600', step: '5', inputmode: 'numeric' });
    inp.value = setup.goal !== '' ? setup.goal : S.settings.goalMinutes;
    inp.addEventListener('input', function () { setup.goal = inp.value; });
    inp.addEventListener('keydown', function (e) { if (e.key === 'Enter') { e.preventDefault(); setupNext(); } });
    body.appendChild(el('div', { class: 'field goal' }, [el('label', { class: 'label', for: 'setup-goal', text: 'Minutes per day' }), inp]));
  }
  var SETUP_STEPS = [['Your subjects', setupSubjectsStep], ['Target grades (optional)', setupTargetsStep], ['Daily study goal (optional)', setupGoalStep]];
  function renderSetup(focusHeading) {
    var st = SETUP_STEPS[setup.step], body = $('setup-body'), keep = body.scrollTop;
    $('setup-step').textContent = 'Step ' + (setup.step + 1) + ' of ' + SETUP_STEPS.length;
    $('setup-title').textContent = st[0];
    body.textContent = ''; st[1](body); body.scrollTop = keep;
    $('setup-back').hidden = setup.step === 0;
    $('setup-next').textContent = setup.step === SETUP_STEPS.length - 1 ? 'Finish' : 'Next';
    if (focusHeading) { body.scrollTop = 0; $('setup-title').focus(); }
  }
  function openSetup(auto) {
    var d = setupDialog();
    if (d.open || !d.showModal) return;
    if (auto && document.querySelector('dialog[open]')) return;
    setup = { step: 0, rows: setupRows(), auto: !!auto, goal: '' };
    renderSetup(false);
    d.showModal();
    $('setup-title').focus();
  }
  function closeSetup() { var d = setupDialog(); if (d.open) d.close(); }
  function setupSkip() {
    S.settings.setupDone = 1; persist(); closeSetup();
    toast('You can run setup again from Settings.');
  }
  function applySubjects() {
    setup.rows.forEach(function (r) {
      if (r.on && !r.subj) { S.subjects.push({ id: uid(), name: r.name, c: S.settings.colourSeq % 6, board: r.board }); S.settings.colourSeq++; }
      else if (r.on && r.subj) r.subj.board = r.board;
      else if (!r.on && r.subj) { var i = S.subjects.indexOf(r.subj); if (i >= 0) S.subjects.splice(i, 1); }
    });
    persist(); afterListChange();
    setup.step = 1; renderSetup(true);
  }
  function setupNext() {
    if (setup.step === 0) {
      var risky = setup.rows.filter(function (r) { return !r.on && r.subj && hasData(r.subj); }).map(function (r) { return r.name; });
      if (risky.length) {
        confirmSheet('Remove these subjects?', risky.join(', ') + (risky.length === 1 ? ' has' : ' have') + ' your data. Their sessions and grades stay saved but show as Removed subject.', 'Remove', applySubjects);
        return;
      }
      applySubjects();
    } else if (setup.step === 1) {
      Array.prototype.forEach.call($('setup-body').querySelectorAll('select[data-sid]'), function (sel) {
        var id = sel.getAttribute('data-sid');
        if (sel.value) S.targets[id] = Number(sel.value); else delete S.targets[id];
      });
      persist(); afterListChange();
      setup.step = 2; renderSetup(true);
    } else {
      var inp = $('setup-goal'), v = Math.min(600, Math.max(5, Math.round(Number(inp.value) || S.settings.goalMinutes)));
      S.settings.goalMinutes = v; S.settings.setupDone = 1;
      persist(); closeSetup(); afterListChange();
      toast('All set.');
    }
  }
  $('setup-next').addEventListener('click', setupNext);
  $('setup-back').addEventListener('click', function () { if (setup.step > 0) { setup.step--; renderSetup(true); } });
  $('setup-skip').addEventListener('click', setupSkip);
  $('setup').addEventListener('cancel', function (e) { e.preventDefault(); setupSkip(); });   // Esc counts as Skip setup, so it never nags
  $('setup-again').addEventListener('click', function () { openSetup(false); });

  /* cloud sync (cloud.js) uses these: what to save, how to load what it fetched, a confirm sheet, and wiping this device.
     The wipe stops every later save too, or the unload and visibility handlers would write the data straight back. */
  window.studyLogConfirm = confirmSheet;
  window.studyLogWipe = function () { wiped = true; try { localStorage.removeItem(KEY); } catch (e) {} };
  window.studyLogData = function () {
    return { subjects: S.subjects, activities: S.activities, tasks: S.tasks, chores: S.chores, grades: S.grades, targets: S.targets, sessions: S.sessions, modules: S.modules, plan: S.plan, habits: S.habits, settings: S.settings };
  };
  window.studyLogApply = function (d) {
    var wasDone = S.settings.setupDone || 0;   // never let an older or unfinished cloud copy switch the guide back on
    ['subjects', 'activities', 'tasks', 'chores', 'grades', 'sessions', 'modules', 'plan', 'habits'].forEach(function (k) { if (Array.isArray(d[k])) S[k] = d[k]; });
    if (d.targets && typeof d.targets === 'object' && !Array.isArray(d.targets)) S.targets = d.targets;
    if (d.settings) Object.keys(S.settings).forEach(function (k) { if (typeof d.settings[k] === 'number') S.settings[k] = d.settings[k]; });
    if (!d.settings || typeof d.settings.subjectsV3 !== 'number') S.settings.subjectsV3 = 0;   // an older cloud copy: run the new-subjects step on it too
    if (wasDone > (S.settings.setupDone || 0)) S.settings.setupDone = wasDone;
    normalise(S);
    persist(); fillSelects(); renderAll(); renderSettings();
    if ($('setup').open) {
      if (setup.auto && d.settings && d.settings.setupDone === 1) closeSetup();   // set up on another device: close quietly
      else { setup.rows = setupRows(); renderSetup(false); }                     // the lists just changed under it: redraw
    }
  };

  document.addEventListener('visibilitychange', tick);
  window.addEventListener('beforeunload', function () { persist(); });

  /* ---------- start ---------- */
  applyTheme();
  applyCritters();
  buildRing();
  if (!reduceMotion) { requestAnimationFrame(sideFrame); requestAnimationFrame(blobFrame); }
  applySidebar();
  fillSelects();
  renderAll();
  renderSettings();
  setView(S.ui.view);
  updateClock();
  persist();
  setInterval(tick, 250);
  // Once a minute: move the timetable's now line and refresh Up next. Skipped while a slot has focus, so keyboard users keep their place.
  setInterval(function () {
    renderUpNext();
    if (S.ui.view === 'plan' && S.ui.planView !== 'list' && !$('tt').contains(document.activeElement)) renderGrid();
  }, 60000);

  /* ASCII look: a terminal status line along the bottom (spinner, what the timer is doing, a session bar, today, a clock)
     and page titles that type themselves out. Runs 10 times a second; does nothing in the other looks. */
  var asciiN = 0, asciiView = '', asciiType = null;
  function asciiLine() {
    if (S.ui.look !== 'ascii') { if (asciiType) { asciiType.el.textContent = asciiType.full; asciiType = null; } asciiView = ''; return; }
    var n = ++asciiN, el_ = elapsed(), run = T.running, W = 28, i, bar = '';
    if (S.ui.view !== asciiView) {                       // a new page: type its title out, one letter per tick
      asciiView = S.ui.view;
      if (asciiType) asciiType.el.textContent = asciiType.full;
      var h = $('view-' + asciiView) && $('view-' + asciiView).querySelector('h1');
      asciiType = h && !h.children.length && !reduceMotion ? { el: h, full: h.textContent, k: 0 } : null;
    }
    if (asciiType) { asciiType.el.textContent = asciiType.full.slice(0, ++asciiType.k); if (asciiType.k >= asciiType.full.length) asciiType = null; }
    var frac = isCountdown() ? Math.min(1, el_ / (T.targetSec * 1000)) : (el_ % 3600000) / 3600000, fill = Math.round(frac * W);
    if (run) {                                           // filled part with a bright '=' running along it, '>' at the head
      var shine = n % (fill + 6);
      for (i = 0; i < W; i++) bar += i < fill ? (i === shine ? '=' : '#') : i === fill ? '>' : '.';
    } else if (el_ > 0) {                                // paused: the head blinks
      for (i = 0; i < W; i++) bar += i < fill ? '#' : i === fill && n % 10 < 5 ? '>' : '.';
    } else {                                             // nothing running: a dot drifts back and forth
      var p = n % ((W - 1) * 2), at = p < W ? p : (W - 1) * 2 - p;
      for (i = 0; i < W; i++) bar += i === at ? 'o' : '.';
    }
    var sub = $('t-subject'), name = sub && sub.selectedIndex >= 0 ? sub.options[sub.selectedIndex].text.toLowerCase() : '';
    var left = run ? '|/-\\'.charAt(n % 4) + ' ' + (isFocus() ? 'focusing' : 'on a break') + (name ? ' · ' + name : '') + ' · ' + $('clock').textContent
      : el_ > 0 ? '= paused · ' + $('clock').textContent : '$ ready' + (n % 10 < 5 ? '_' : ' ');
    var now = new Date(), hm = ('0' + now.getHours()).slice(-2) + (n % 10 < 5 ? ':' : ' ') + ('0' + now.getMinutes()).slice(-2);
    var right = 'today ' + $('today-big').textContent + ' · streak ' + $('streak-big').textContent + ' · ' + hm;
    if ($('ab-left').textContent !== left) $('ab-left').textContent = left;
    $('ab-bar').textContent = '[' + bar + '] ' + ('  ' + Math.round(frac * 100)).slice(-3) + '%';
    if ($('ab-right').textContent !== right) $('ab-right').textContent = right;
  }
  setInterval(asciiLine, 100);
  setTimeout(function () { if (!S.settings.setupDone) openSetup(true); }, 600);
  setTimeout(function () { $('ring').classList.remove('intro'); }, 900);
})();
