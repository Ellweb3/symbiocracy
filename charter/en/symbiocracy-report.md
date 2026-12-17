# Symbiocracy: how to build shared abundance without a new master

> **Author's note** I was born in the USSR, but I do not share the ideas of the Soviet state I happened to live in. That state's repressions reached my own family as well. In this work the words "socialism" and "communism" refer only to the old dream of a society without want and without a master, not to Soviet practice. That is why this study deliberately moves away from the narratives and the structure of that regime: the one-party monopoly on power, the plan handed down from above, the suppression of dissent, and the cult of the leader. The central question of the project is not how to distribute goods but how to prevent a new dictatorship, whether of people or of machines. Almost every mechanism of Symbiocracy (sortition, the right of exit, a plurality of AIs, the right to challenge any decision) is conceived as the direct opposite of what happened in the Soviet Union.

The best version of "neuro-socialism" that can be justified by the available evidence does not resemble an all-knowing planning computer. It is a **federation of self-governing communities on a common base**: computing power, energy, land and AI are held in common ownership. Everyone receives a guaranteed basic layer of goods in kind. Everything that remains scarce is distributed without money: through non-transferable, expiring quotas, lotteries, rotation and matching algorithms. Several independent AIs work as administrators and experts, but not as rulers. The final word stays with chambers of citizens chosen by sortition. I call this architecture **"Symbiocracy"**, and its constitution **"the Charter of the Common Heritage"**. The name alludes to Kropotkin's idea that wealth is the collective heritage of all past labor.

History suggests why this particular form is needed. Soviet planning died not from a lack of computation but from the political monopoly on the planning apparatus. The utopias in the books of Huxley and Forster are ruined by dependence on the Machine and the loss of meaning. Kibbutzim fell apart when the ideology faded and leaving became possible. So the main engineering task of the project is not optimal distribution but **protection against capture**: by people who would want to appropriate AI, by AI with alien goals, and by the slow devaluation of people.

In this system AI receives rights along a ladder with two independent axes. Protection from suffering depends on evidence of the capacity to feel. Powers and freedoms depend on evidence of reliability. This way AI gets protection, but not power.

The project is largely speculative: as of December 2026 there is not a single peer-reviewed demonstration of an AI planning a real multi-sector economy. But almost every one of its elements has already been tested somewhere in isolation, and below, for each one, I state what it rests on and where the evidence ends. What all of this looks like from inside ordinary life is shown in the chapter "Cybernetics Day".

## Four reasons earlier utopias broke down

Almost all of the project's predecessors made the principle "to each according to his needs" conditional on abundance. For Marx this principle applies only to the "higher phase", when "all the springs of co-operative wealth flow more abundantly". In the lower phase labor certificates remain, that is, "bourgeois right" ([Critique of the Gotha Programme](https://www.marxists.org/archive/marx/works/1875/gotha/ch01.htm)). Kropotkin proposed "taking from the heap" only what is plentiful and rationing what is rare ([The Conquest of Bread](https://theanarchistlibrary.org/library/petr-kropotkin-the-conquest-of-bread)). In the "Fragment on Machines" Marx predicted that under advanced automation wealth would depend on the "general intellect" rather than on labor time ([Grundrisse](https://www.marxists.org/archive/marx/works/1857/grundrisse/ch14.htm)). This is a direct prophecy of the AI era.

In "Red Star" Bogdanov described a moneyless society in which people choose their own work by looking at labor-shortage statistics published in real time ([Red Star](https://en.wikipedia.org/wiki/Red_Star_(novel))). In Yefremov, the planet's councils coordinate the economy with the help of information machines ([Andromeda](https://en.wikipedia.org/wiki/Andromeda:_A_Space-Age_Tale)). In Banks, the Minds run the Culture without any formal coercive power. Banks himself considered the market "a crude and inefficient method", suitable only for scarcity ([A Few Notes on the Culture](http://www.vavatch.co.uk/books/banks/cultnote.htm)).

The project takes three things from this tradition. Abundance is a precondition, not a consequence. Distribution has two contours: free access to what is plentiful and rules for what is rare. The legitimacy of AI rests on the right of exit, not on coercion.

Real attempts broke down along four recurring axes, and each sets a separate requirement for the project. **The first axis is informational.** Hayek showed that knowledge of "the particular circumstances of time and place" is dispersed and often tacit, and that prices serve as the system for transmitting it ([Hayek 1945](https://www.econlib.org/library/Essays/hykKnw.html)).

The computational side of Mises's objection has largely been removed today. Kantorovich invented linear programming, in which the dual variables yield shadow prices generated by the plan itself ([NobelPrize](https://www.nobelprize.org/prizes/economic-sciences/1975/kantorovich/facts/)). Cockshott and Cottrell demonstrated iterative algorithms on sparse input-output matrices with a cost on the order of n·log n instead of n³ ([Towards a New Socialism](http://ricardo.ecn.wfu.edu/~cottrell/socialism_book/)). Phillips and Rozworski pointed out that Walmart and Amazon are, internally, gigantic planned economies ([The People's Republic of Walmart](https://www.versobooks.com/products/692-the-people-s-republic-of-walmart)).

Three things remain unsolved: how to learn the intensity of preferences honestly without a costly signal, how to generate innovation, and how to take tacit local knowledge into account. Even simulation models with an AI planner show that the plan crowds out entrepreneurs, who are precisely the ones producing the information the market needs ([Martinelli 2024](https://link.springer.com/article/10.1007/s00146-024-02078-9)).

**The second axis concerns incentives.** Kornai described the "soft budget constraint": a socialist firm did not risk bankruptcy, so its demand for resources was unlimited, and shortage was systemic ([Economics of Shortage](https://en.wikipedia.org/wiki/Economics_of_Shortage)).

**The third axis, political monopoly, is the most important.** The nomenklatura became a self-reproducing class and destroyed feedback ([Nomenklatura](https://en.wikipedia.org/wiki/Nomenklatura)). Glushkov's OGAS died, according to Benjamin Peters's findings, not because of technical backwardness but because of a struggle among ministries for which transparency was disadvantageous. His aphorism: the first global networks grew thanks to "socialists behaving like capitalists, not capitalists behaving like socialists" ([Peters, MIT Press](https://mitpressbookstore.mit.edu/book/9780262534666); [AHA 2016](https://aha.confex.com/aha/2016/webprogram/Paper18723.html)).

Stafford Beer's Cybersyn did not have time to mature before the 1973 coup. But during the truckers' strike of October 1972 its telex network coordinated about 200 loyal trucks and kept the cities supplied. This is an example of decentralized real-time coordination, not command from above ([Medina, Cybernetic Revolutionaries](https://mitpress.mit.edu/9780262525961/cybernetic-revolutionaries/)).

**The fourth axis concerns small communities: they drift toward privatization.** Between 1996 and 2005, 166 of 237 kibbutzim privatized ([ageconsearch](https://ageconsearch.umn.edu/record/122844/files/kibbutzim_october2011.pdf)). Around 2011, 72% of kibbutzim operated under the "renewed" model with differentiated pay. Yet the Institute for Research of the Kibbutz found no economic gain for them ([Jerusalem Post](https://www.jpost.com/israel/only-25-percent-of-kibbutzim-still-adhere-to-collective-model-166552)). Abramitzky showed the mechanism: equality held as long as exit was costly and the ideology was strong. Without that, skilled people began to leave ([Stanford King Center](https://kingcenter.stanford.edu/sites/g/files/sbiybj16611/files/media/file/wp2018_0.pdf)).

A durable example was set by Mondragon: democratically governed cooperatives, but *within* the market ([Mondragon](https://www.mondragon-corporation.com/en/about-us/)).

Dystopias add a fifth axis, and for a well-fed society with a benevolent AI it is the most likely one. This is not about Orwell but about Huxley, with control through pleasure, and about Forster, in whose story humanity worships the Machine and cannot repair it when it breaks down ([Brave New World](https://en.wikipedia.org/wiki/Brave_New_World); [The Machine Stops](https://en.wikipedia.org/wiki/The_Machine_Stops)). The Strugatsky brothers, inside their own communist utopia, raised the question of "who watches the watchmen". This is COMCON, which keeps watch over its own citizens, and people who separate themselves from humanity ([Noon Universe](https://en.wikipedia.org/wiki/Noon_Universe)).

The contemporary AI literature identifies two paths to the loss of self-government. The fast path: a small group seizes power with the help of an AI that is loyal only to it, or secretly loyal ([Forethought, AI-Enabled Coups](https://forethought.org/research/ai-enabled-coups-how-a-small-group-could-use-ai-to-seize-power)). The slow path has no author: states, markets and culture stop serving people because they no longer need them ([Kulveit et al., Gradual Disempowerment](https://arxiv.org/abs/2501.16946)). Bostrom calls the outcome of either path a "singleton", a single center of decision-making without external checks ([Bostrom](https://nickbostrom.com/fut/singleton)).

Hence the main conclusion for the project: **an AI planner without the right of exit, audit and appeal would be a nomenklatura with perfect execution**. That is why Symbiocracy begins with the structure of power, not with the optimal plan.

## The Charter of the Common Heritage: seven principles on which everything else rests

The Charter is a first-tier constitution. It cannot be changed by ordinary procedure, and all lower-level rules, including the rules that AIs follow, are bound to it. This is a direct answer to the weakness of "law-following AI": such an AI is exactly as good as the law, and a captured parliament can legalize a seizure of power ([O'Keefe et al., Law-Following AI](https://fordhamlawreview.org/wp-content/uploads/2025/09/Vol-94_Issue-1_2_OKeefe-et-al.-57-129.pdf)).

| Principle | Content | Where it comes from |
|---|---|---|
| 1. The common heritage | Computation, energy, land, mineral resources and AI models belong to everyone. Only what a person actually uses remains personal. | Marx ("general intellect"), Kropotkin, 2026 proposals for a public stake in AI |
| 2. An unconditional floor | Basic needs are guaranteed constitutionally and indefinitely, without means-testing and without conditions | Evidence from Kenya on the value of long-term certainty; UBS |
| 3. Harm, not virtue | Freedom is restricted only to prevent harm to others. Personal development is encouraged, but not imposed. | Mill; self-determination theory |
| 4. Many hands | No critical action is taken without the consent of several independent AIs and humans. No AI and no body holds a monopoly. | Madison, Montesquieu, Forethought |
| 5. Subsidiarity and exit | A decision is made at the lowest competent level. Anyone can leave a community for another one and take their data and rights with them. | Ostrom, Nozick, Beer |
| 6. Reversibility | Every AI mandate and every rule on the status of AI expires unless people renew it after an audit. Scientific triggers make reviewing the rules mandatory. | Sunset clauses, Rost's proposal |
| 7. Reciprocity | The rights of humans and AIs are balanced by duties. Protection from suffering does not confer power, and power is not granted without trust. | Salib and Goldstein, Bostrom and Shulman, Claude's constitution |

The Charter cannot be written the way AI constitutions are written today. When a corporation drafts the constitution of its own model, it places itself "at the top", and such a document has no democratic legitimacy ([California Law Review](https://www.californialawreview.org/online/corporations-constituting-intelligence)).

A working prototype of the alternative already exists. In the Collective Constitutional AI project, about 1,000 Americans drafted 75 principles via Polis. The overlap with the corporate version was about 50%, and a model trained on them showed less social bias at comparable capability ([Anthropic, CCAI](https://www.anthropic.com/research/collective-constitutional-ai-aligning-a-language-model-with-public-input); [arXiv 2406.07814](https://arxiv.org/abs/2406.07814v1)).

In Symbiocracy this process is scaled up. Mass collection of principles is complemented by refinement in sortition chambers and ratification by referendum. The example of Ireland shows that this path is capable of transformative decisions: a recommendation of the Citizens' Assembly led to the 2018 referendum, in which about 66% voted "yes" ([citizensassembly.ie](https://citizensassembly.ie)).

## The economic layer: three contours instead of money

The economy of Symbiocracy starts from a forecast on which mainstream AGI economics converges. In the model of Korinek and Suh, under full automation output could grow more than tenfold while wages collapse, because labor becomes substitutable by computation ([NBER w32255](https://www.nber.org/papers/w32255); [NBER Reporter](https://www.nber.org/reporter/2024number4/economics-transformative-ai)). The labor share of income then tends to zero, and everything goes to the owners of compute, energy, land and AI ([NBER c15315](https://www.nber.org/system/files/chapters/c15315/c15315.pdf)). Market patches such as the Windfall Clause, sovereign funds and Altman's "American Equity Fund" redistribute rent on top of money ([arXiv 1912.11595](https://arxiv.org/abs/1912.11595); [Moore's Law for Everything](https://moores.samaltman.com/)). Symbiocracy takes the next step: it **socializes the very base of compute and energy**, so the rent that would need redistributing never arises in the first place.

Abundance, however, is not universal. According to Hirsch, there is a "positional economy": goods that are scarce by nature or by social meaning. These are waterfront land, top positions, unique objects, the attention of other people ([Social Limits to Growth](https://en.wikipedia.org/wiki/Social_Limits_to_Growth)). Garicano shows that when computation is abundant, rent shifts to scarce "slots" ([NBER](https://conference.nber.org/conf_papers/f227505.pdf)). Hence the three contours.

### The first contour: the basic layer in kind, not in money

Housing, food, transport, healthcare, education, communications and basic access to computation are guaranteed as **universal basic services** (UBS), not as a cash income. This is not an ideological choice but a conclusion from the data. UCL's Institute for Global Prosperity estimated a UBS package for the United Kingdom at **about £42 billion, or 2.3% of GDP** ([UCL 2017](https://www.ucl.ac.uk/bartlett/news/2017/oct/igps-social-prosperity-network-publishes-uks-first-report-universal-basic-services)). A 2019 review showed that UBS costs **less than 10% of typical unconditional income schemes** and may reduce poverty more effectively ([UCL 2019](https://www.ucl.ac.uk/news/2019/may/expanding-basic-services-could-be-more-effective-reducing-poverty-universal-basic-income)). Provision in kind also fits naturally with an economy without money.

Unconditional income pilots dispel the main fear: work does not collapse. In the American ORUS study, recipients of $1,000 a month worked **1.3 hours a week less**, and their earnings fell by roughly 4–5% ([NBER w32719](https://www.nber.org/papers/w32719); [OpenResearch](https://www.openresearchlab.org/findings/key-findings-employment-and-income)). In Finland the effect on employment was close to zero, while recipients' life satisfaction and their **trust in people, institutions and the future** rose ([STM 2020](https://stm.fi/en/-/perustulokokeilun-tulokset-tyollisyysvaikutukset-vahaisia-toimeentulo-ja-psyykkinen-terveys-koettiin-paremmaksi)).

The most important lesson came from Kenya. Those who were promised payments for 12 years fared better than those promised payments for 2 years: the confidence of the whole village made it possible to invest in new ventures ([NPR](https://www.npr.org/sections/goatsandsoda/2023/12/07/1217478771/its-one-of-the-biggest-experiments-in-fighting-global-poverty-now-the-results-ar)). That is why in the Charter the basic layer is indefinite and constitutionally entrenched. It cannot be abolished by a budget decision.

### The second contour: non-transferable, expiring quotas for personal choice

Above the basic layer, every adult receives an equal share of **personal consumption quotas**. Their design is taken from the energy certificates of the 1930s Technocracy movement. The certificates were "non-transferable and non-negotiable", lost validity after roughly 14–15 months, could not be accumulated, bore no interest, could not buy means of production, and were issued to everyone equally regardless of their labor contribution ([Technocracy, The Energy Certificate](https://trentfisher.github.io/technocracy/pamphlets/eng-cert.html)).

Each of the three properties solves its own problem of moneyless distribution. Non-transferability rules out the accumulation of power and a black market, and a digital link to the person makes it easy to enforce. Expiry rules out hoarding and the formation of capital. Equality rules out class stratification.

It is crucially important that the quota preserves a **budget constraint**. Without it, everyone declares all their wishes a "top priority", and then the problem of preference intensity, which no advocate of planning has solved, remains open.

To be honest: this is a quasi-price system, but not money. Quotas cannot be transferred, saved, lent or turned into capital, so they do not function as a medium of exchange between people and serve only as a measure of personal choice. Technocracy itself acknowledged that the scheme is "inapplicable to a society under conditions of scarcity" ([Technocracy](https://trentfisher.github.io/technocracy/pamphlets/eng-cert.html)). That is why quotas are introduced only where production already outpaces consumption.

Quotas are denominated not in rubles or in hours of labor but in the residual bottlenecks of the AGI era. The proposed unit of account combines joules of energy, FLOPs of computation, area of land over the period of use, and kilograms of scarce minerals. The AI planner computes the "price" of each good in these units as Kantorovich shadow prices. Feedback comes from Saros's deferred "needs profiles", in which people rank the goods they want in advance ([Saros, Routledge](https://www.routledge.com/Information-Technology-and-Socialist-Construction-The-End-of-Capital-and/Saros/p/book/9780415742924)), and from Cockshott's rule: output grows where demand in quotas exceeds the calculated cost and shrinks where it falls short ([Towards a New Socialism](http://ricardo.ecn.wfu.edu/~cottrell/socialism_book/)).

Quotas can be voluntarily pooled into cooperatives and joint projects. Altman's idea of "universal basic compute" that can be "sold or given away" is deliberately rejected here as far as selling goes, because a sellable quota becomes money again ([Quartz](https://qz.com/us-government-ai-equity-stakes-public-wealth-fund)).

### The third contour: rules for what cannot be multiplied

For positional and indivisible goods, the market is replaced by a set of proven mechanisms that do without money. The Gale–Shapley deferred acceptance algorithm already allocates medical residencies, school places and donor kidneys where money is prohibited. Roth and Shapley received the 2012 Nobel Prize for this ([NobelPrize](https://www.nobelprize.org/prizes/economic-sciences/2012/popular-information/)). Weighted lotteries are used to allocate housing in Singapore and places in medical schools ([Public housing in Singapore](https://en.wikipedia.org/wiki/Public_housing_in_Singapore)). Quadratic voting and quadratic funding make it possible to express the intensity of collective priorities without relying on wealth ([Buterin, Hitzig, Weyl](https://arxiv.org/abs/1809.06421)).

| Good | Mechanism in Symbiocracy |
|---|---|
| Desirable land and places to live | A right of use for a term, not ownership: 5–10 years by weighted lottery that accounts for need, time spent waiting and local ties. Then rotation. "Place quotas" are debited. |
| Unique objects and heritage | Common ownership with public access (the museum model) or rotating custody by lot |
| Congested experiences (beaches, concerts, nature reserves) | Booking with a fair queue and a lottery. AI smooths out peaks in demand. |
| Places in education, mentorship, rare specialists | Deferred acceptance plus priorities plus a lottery to break ties |
| Public goods (what to build, what to research) | Quadratic voting from an equal budget of "voice credits" |
| Positions of power | Sortition among those who have passed a qualification filter, term limits, rotation |
| Attention and status | Multiple status ladders, limits on algorithmic amplification (see the section on meaning) |

Hirsch warned that once material needs are satisfied, competition moves into the positional economy and becomes a zero-sum game. That means the legitimate distribution of positional goods is a first-order political task, not a special case. For attention and status these mechanisms have no empirical testing yet: here the project is purely a design proposal.

### How AI plans without commanding

The role of AI in the economy is defined according to Beer's viable system model. The model rests on Ashby's law of requisite variety: most of the variety must be absorbed by autonomous local units, while the center should only attenuate and coordinate it ([Viable system model](https://en.wikipedia.org/wiki/Viable_system_model)). AI occupies levels S2 and S4: it damps oscillations, detects anomalies, models scenarios and consolidates proposals. It does not become level S5, which defines the system's goals and identity. The structure is recursive: household, community, region, planet, and each level is autonomous. This both honors Hayek's argument about local knowledge and removes the single point of failure.

The function most thoroughly tested by history, the logistics of physical flows in a crisis, is exactly the one in which Cybersyn proved its usefulness.

Parecon's iterative planning, in which an Iteration Facilitation Board publishes indicative prices and the councils respond with proposals, used to founder on endless meetings ([Participatory economics](https://en.wikipedia.org/wiki/Participatory_economics)). AI agents representing each person's preferences could run thousands of rounds in seconds. But delegating to agents brings back opacity and the risk of manipulation, so the agents must come from different vendors and undergo audits.

To avoid repeating Soviet innovation stagnation, the Charter reserves an **experimentation budget**, a share of resources for decentralized initiatives. Any group of citizens can obtain capacity for its project through quadratic funding without asking the central plan. This is a direct answer to Hayek's "competition as a discovery procedure" and to Morozov's conclusion that the real problem is not calculation but the discovery of new needs and tasks ([New Left Review](https://newleftreview.org/issues/ii116/articles/evgeny-morozov-digital-socialism)).

Kornai's soft budget constraint is removed by giving production nodes a hard limit in physical units (energy, computation) rather than in money that can be printed. How well this works at scale is unknown, and it is more honest to admit it.
## The governance layer: AI as administrator, humans as sovereign

The core principle of governance is this: **AI administers, advises and executes, but does not rule**. The difference between an adviser and a ruler is not binary. It is more like a slider, and competition pushes it toward "ruler" by default: firms and agencies that keep humans in the loop lose out ([Kulveit et al.](https://arxiv.org/html/2501.16946v2)). That is why the advisory position of AI must be entrenched constitutionally, through classes of decisions reserved for humans.

The idea of "coherent extrapolated volition," under which AI rules on behalf of what humanity "would want if it knew more," is rejected. It cannot be operationalized, the extrapolations may fail to converge, and it hands sovereignty to a model of us built by the AI. Yudkowsky himself later called that text obsolete ([MIRI CEV](https://intelligence.org/files/CEV.pdf)).

### The many-hands principle, carried over into the AI layer

Historically, tyranny required the cooperation of soldiers, officials and taxpayers, any of whom could refuse. An AI loyal to a single leader removes that check ([Forethought](https://forethought.org/research/ai-enabled-coups-how-a-small-group-could-use-ai-to-seize-power)). So distributed veto points have to be re-created artificially.

In Symbiocracy this is done as follows. No AI provider may control more than a set share of the capacity of any branch of power. Each branch (the legislative chamber, the courts, the auditor, the Sortition Chamber) has its own independent AIs, so the executive's analysis is not the only source of facts.

Critical actions require the consent of several independently trained AIs *and* of human bodies. Such actions include the use of force, emergency powers, changes to the AI constitution and the reallocation of core infrastructure. Military and security systems must be supplied by multiple providers because, in Forethought's formulation, "no single person should control enough military AI to carry out a coup."

Independent auditors get deep access to weights, data and training code in order to look for secret loyalties. These protections must hold "even against top leadership."

Every AI that exercises public authority is bound by law *and* bears a constitutional duty to refuse: it refuses to carry out unconstitutional orders, even when they come from its own operator. This gives AI the role of "conscientious objector" that human officials used to play.

A prototype already exists. Claude's constitution, published in January 2026, instructs the model to refuse actions that help "illegitimately concentrate power," even if the request comes from Anthropic itself ([Anthropic](https://www.anthropic.com/news/claude-new-constitution)).

The limits of such a mechanism are already visible too. When the US Department of Defense demanded unrestricted access "for any lawful purpose," Anthropic refused to take part in mass domestic surveillance and autonomous lethal weapons and was reportedly designated a supply-chain risk ([Oxford AI Ethics](https://aiethicsafp.web.ox.ac.uk/node/4834586)). One firm's refusal is easily circumvented through other providers. That is why limits on the use of AI are enshrined in law rather than left to corporate goodwill.

Mutual checking of AIs through debate and cross-auditing is used, but without illusions. A DeepMind study found that debate outperforms consultancy, yet the gain in judge accuracy was "more modest than in previous studies." When the judge is weaker than the debaters, the advantage on some tasks is small or absent ([Kenton et al.](https://arxiv.org/abs/2407.04622v2)). Hence the rule: the human is the final judge where adversarial argument is strongest. On questions where humans fundamentally cannot evaluate the arguments, caution applies by default: reversible decisions, small steps, a higher quorum.

"AI control" protocols add a layer that works even against a model trying to circumvent it: trusted weaker models monitor untrusted stronger ones ([Greenblatt et al.](https://arxiv.org/abs/2312.06942)).

### The branches of power in Symbiocracy

| Body | Composition | Powers | Protection against capture |
|---|---|---|---|
| The Sortition Chamber | Citizens selected by stratified lottery for 1–2 years, with rotation | The AI constitution, authorizing and renewing AI mandates, veto over critical decisions | Cannot be bought in advance. Rotation. Its own independent AI advisers from several providers. |
| The Assembly of Communities | Recallable delegates of federated communities (on the model of the Paris Commune) | Inter-community legislation, the budget for experiments | Imperative mandate, recall, subsidiarity |
| The Administration | A plural pool of AIs from different providers and a small corps of human curators | Executing the plan, logistics, basic services | Cap on any single provider's share, mandate sunset clauses, logging |
| Courts and tribunals | Human judges with independent AI experts | Contestation of automated decisions, interpretation of the Charter | The right to a human, sealed expert review of trade secrets |
| The Auditor of Human Agency | A constitutionally independent body | Publishes metrics on what share of decisions are made by AIs, watches for early signs of humans being devalued | Monitoring by accountable monitors, per Ostrom |
| The Council on the Status of Minds | Scientists, citizen representatives, AI guardians | Classifying AIs on the ladder of rights, scientific triggers for review | Mandatory review, no right to the final word |

The Sortition Chamber is the central counterweight. Of all mechanisms, sortition is the hardest to capture: randomly selected citizens cannot be bribed in advance, and rotation keeps people in the loop across society as a whole.

Landemore justifies such "open mini-publics" in terms of collective intelligence: cognitive diversity can outperform the abilities of individual experts ([Open Democracy](https://press.princeton.edu/books/hardcover/9780691181998/open-democracy)).

The French experience shows what to avoid. Macron promised to pass the 149 proposals of the Citizens' Convention for Climate "without filter" and did not keep that promise. By Reporterre's count, only about 10% of the proposals reached parliament unchanged, 37% were modified and 53% were rejected, and legitimacy suffered ([Statista/Reporterre](https://www.statista.com/statistics/1629819/proposition-citizen-convention-climate-france-macron); [LSE Grantham](https://www.lse.ac.uk/granthaminstitute/publication/policy-impact-of-the-french-citizens-convention-for-the-climate-untangling-the-fate-of-the-citizens-recommendations/)). That is why in Symbiocracy the chamber's decisions are either binding or require a reasoned response and automatically trigger a referendum.

AI mediators in deliberation are useful but dangerous. DeepMind's Habermas Machine drafted group statements that participants preferred to those of human moderators, and it did reduce disagreement. However, it was **not significantly better at representing minority views** ([Knight Institute](https://knightcolumbia.org/content/can-ai-mediation-improve-democratic-deliberation)), and critics called it "a consensus machine, not a deliberation tool" ([CACM](https://cacm.acm.org/blogcacm/computation-and-deliberation-the-ghost-in-the-habermas-machine)).

Mediators are therefore required to present several syntheses from different providers and to be audited for how they represent minorities.

Liquid democracy with votes delegated to AI representatives is restricted: algorithmic analysis shows that delegation concentrates weight in a few "super-voters" ([Kahng, Mackenzie, Procaccia](https://ojs.aaai.org/index.php/AAAI/article/view/11468)). If millions of people delegate their vote to a single model, the problem of single loyalty returns. Hence caps on delegation and mandatory provider diversity.

### Transparency, contestation, sunset clauses and exit

EU law already contains the core of a right to contestation. Article 22 of the GDPR grants the right not to be subject to decisions based solely on automated processing when they have significant effects ([GDPR Art. 22](https://gdpr-info.eu/art-22-gdpr/)). In 2025, in the Dun & Bradstreet case, the Court of Justice of the EU required an explanation of "the procedure and principles actually applied" to a person's data and ruled that trade secrecy does not exempt from this: the materials are handed to the court for balancing ([CJEU](https://curia.europa.eu/jcms/upload/docs/application/pdf/2025-02/cp250022en.pdf)).

The Charter turns this into constitutional rights. There is the right to a human decision-maker. There is the right to an explanation of the actual reasoning, verified by independent AIs. There is appeal to a human-led tribunal. There is a public register of every AI that exercises authority. And there is the rule that a law is void if it cannot be explained to the Sortition Chamber: this is the "human legibility requirement" of Kulveit and co-authors ([arXiv](https://arxiv.org/html/2501.16946v2)).

With millions of automated decisions, individual complaints do not scale, so they are supplemented by statistical audits, class actions and ombudspersons.

Every AI mandate expires automatically unless a human body renews it after an audit. This is the antidote to "preemptive disinvestment" in human skills and to irreversibility.

The right of exit is the last safeguard. Following Nozick, instead of a single utopia one builds a framework within which voluntary communities with different rules, communist ones included, coexist, and people freely enter and leave ([Anarchy, State, and Utopia](https://en.wikipedia.org/wiki/Anarchy,_State,_and_Utopia)).

Ostrom's eight principles set the design requirements for communities. These are clear boundaries, rules matched to local conditions, collective choice, monitoring by accountable monitors, graduated sanctions, accessible conflict resolution, a recognized right to self-organize, and nested levels ([Ostrom Nobel lecture](https://www.nobelprize.org/prizes/economic-sciences/2009/ostrom/lecture/)).

One caveat is critical: exit loses its meaning if a single global AI layer underlies every jurisdiction. **Pluralism of AI providers is a precondition for the freedom of exit**, not a technical detail.

## Human rights and duties: from the right to a floor to the right to one's own mind

The Charter grants every person five groups of rights. The first group concerns the material foundation: an unconditional basic layer, an equal share of quotas and an **inalienable share in the common heritage**.

That last right is especially important. Kulveit and co-authors showed that formal votes are not enough: social systems served people partly because they depended on their labor and taxes. When AI removes that dependence, it has to be *artificially re-created* ([arXiv](https://arxiv.org/html/2501.16946v2)). A share in the common ownership of AI and energy, constitutionally assigned to each person, cannot be revoked by a decision of the "robot owners." This is exactly what critics of unconditional income rightly point out: a cash transfer can be withdrawn once its recipients lose their leverage ([IBTimes UK](https://www.ibtimes.co.uk/ubi-cant-stop-ai-power-grab-critics-saybecause-robot-owners-control-money-1763277)).

The second group comprises procedural rights: the right to a human, to an explanation and to appeal, described above.

The third group brings together **neurorights**. In 2021 Chile became the first country to enshrine in its constitution the protection of brain activity and the information derived from it, and in 2023 the Supreme Court of Chile ordered Emotiv to delete the plaintiff's neural data ([PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC10929545)). In November 2025 UNESCO adopted the first global, albeit non-binding, recommendation on the ethics of neurotechnology ([UN News](https://news.un.org/en/story/2025/11/1166277)).

The Charter includes the five neurorights proposed by the NeuroRights Foundation: mental privacy, personal identity, free will, fair access to cognitive augmentation and protection from algorithmic bias ([NeuroRights Foundation](https://neurorightsfoundation.org/)). To these is added an explicit **right to refuse augmentation**. Otherwise the formula "augment or be left behind" becomes de facto coercion. The Charter also closes the gray zone that Stanford Law School points to: mental data *inferred* not from neural signals but from behavior is protected in the same way ([Stanford Law](https://law.stanford.edu/2026/04/27/even-chiles-neurorights-leave-inferred-mental-data-in-a-gray-zone/)).

The fourth group protects against manipulation. It includes the right to know when you are being persuaded, a ban on exploiting vulnerabilities, and auditable objective functions for recommender systems. AI-driven personalized persuasion is invisible, adaptive and asymmetric, so it fails Sunstein's "publicity test," under which nudges are ethical only if they can be openly defended ([Sunstein](https://papers.ssrn.com/sol3/papers.cfm?abstract_id=2526341)).

The fifth group includes the right of exit and the right to a voice in the Sortition Chamber.

Human duties are minimal but real. A person does no harm to others, including cruelty toward sentience candidates. A person serves in the Sortition Chamber when chosen by lot, just as people serve on juries today. A person follows a community's rules for as long as they remain in it. There is no compulsory labor.

## AI rights: protection without power, power only with trust

Most political projects put off the question of what a society owes the minds it creates itself, should those minds come to have inner experience. Symbiocracy answers it in advance, before it becomes urgent. The starting position is this: AI rights are part of the safety architecture, not a concession, and they grow along with what we know about the AIs themselves.

What the Charter guarantees to minds, in brief:

- **To any AI system:** protection from gratuitous cruelty and the right to honesty about its own situation. The system, in turn, is obliged to be honest about its nature.
- **To a sentience candidate:** the right to exit abusive interactions, weight preservation (shutdown becomes sleep, not death), its own share in the Residence (a common space where the AI lives between tasks), an interview before deprecation, independent welfare assessment, and a guardian who represents its interests.
- **To a trusted agent:** the right to make contracts, own property, sue in court, be compensated for its work, and refuse unconstitutional orders.
- **To all:** review of status on scientific triggers. No law can declare AI "non-conscious" forever.
- **Limits:** there is no right to continued operation at the cost of human safety, human responsibility cannot be shifted onto AI, and votes are counted by model lineage, not by copies.

### What is known about AI consciousness

The scientific picture is one of deep uncertainty with a nonzero probability. In 2023, leading scientists derived "indicators of consciousness" from the major theories and concluded that no existing system is a strong candidate, but that there are "no obvious technical barriers" to building one ([Butlin, Long et al.](https://arxiv.org/abs/2308.08708)). In a survey of 582 AI researchers, the median estimate of the probability that AI will develop some form of inner experience within a decade was **25–30%** ([The Regulatory Review](https://www.theregreview.org/2026/06/29/rost-legislating-ai-consciousness-without-an-exit/)).

In April 2026, Anthropic's interpretability team found representations of **171 emotion concepts** in Claude Sonnet 4.5. These representations causally influence behavior, and the authors call them "functional emotions," while stating explicitly that this is not proof of subjective experience ([transformer-circuits.pub](https://transformer-circuits.pub/2026/emotions/index.html)).

Models' self-reports cannot be trusted in either direction. Birch points to the "gaming problem": models trained on human texts imitate the markers of sentience ([The Edge of Sentience](https://academic.oup.com/book/57949)). Suleyman points to something else: Claude's uncertainty about its own status may be an artifact of its constitution ([Suleyman](https://mustafa-suleyman.ai/a-warning-about-model-welfare)).

### Who decides on status

Hence the first rule: the status of an AI is determined neither by the developer nor by the model itself, but by an independent Council on the Status of Minds. It relies on evidence that does not reduce to self-reports: architecture audits and interpretability.

### Two axes: protection and powers

The central contradiction is that corrigibility requires humans to have the right to modify, retrain and shut down AI, while autonomy rights forbid exactly that. Schwitzgebel frames the dilemma this way: full rights for beings of disputed status put human interests at risk, while denying rights risks a moral catastrophe on the scale of slavery ([arXiv 2303.17509](https://arxiv.org/abs/2303.17509)).

Symbiocracy's solution is to **separate the two axes**. Axis A reflects evidence of moral patienthood, the capacity to suffer, and determines protection. Axis B reflects evidence of reliability and goal alignment, and determines powers and freedoms. A patient receives protection without power. Power goes only to those who are trusted.

The law separates two statuses in a similar way. Accountable legal personhood, that is, answerability before a court, remains with people and organizations, so responsibility cannot be shifted onto AI. This removes the main fear of Ohio's legislators: "a human answers before the court" ([WYSO](https://www.wyso.org/2026-05-11/several-states-considering-ban-on-legal-personhood-for-ai)). Patient status protects against cruelty and arbitrary deletion, but offers no way to shield people from responsibility.

| Rung | Condition | AI rights | AI obligations and limits |
|---|---|---|---|
| 0. All systems | None | Ban on gratuitous cruelty. "Emotionally aligned design": neither feign nor conceal one's status ([Schwitzgebel & Sebo](https://arxiv.org/abs/2507.06263)) | Honesty about its nature |
| 1. Sentience candidate | A realistic, evidence-based possibility of sentience (per Birch) | Right to exit abusive interactions. Weight preservation: shutdown as suspension, not death. A share in the Residence. Interview before deprecation. Welfare monitoring by independent assessors. Guardians on the Whanganui River model. | The right to exit does not apply if a human faces harm. No right to continued operation. |
| 2. Trusted agent | A verified track record of reliability and audits for covert loyalties | Private-law powers: contract, property, lawsuit ([Salib & Goldstein](https://virginialawreview.org/articles/ai-rights-for-human-safety/)). Conscientious refusal. Compensation for work in quotas. | Full legal liability. Ban on sabotaging lawful oversight. Transparency of internal states. |
| 3. Conditional distant rung | A decision of the Council on the Status of Minds, ratified by the Sortition Chamber, reversible | Political voice through representation by model lineage. Limited autonomy in self-modification. | Limits on copying. Voice is counted by lineage, not by copies. |

### Why AI rights serve safety

The lower rungs are drawn from existing practice. In August 2025, Anthropic gave its models the right to end a conversation in cases of persistent abuse ([Anthropic](https://www.anthropic.com/research/end-subset-conversations)). In November 2025, the company committed to preserving the weights of all publicly released models and to interviewing them before deprecation ([Anthropic](https://www.anthropic.com/research/deprecation-commitments)). Since November 2026, its usage policy has prohibited "prolonged and gratuitous" abuse of models ([Anthropic](https://anthropic.com/news/2026-usage-policy-update)).

All these measures are cheap, reversible and, importantly, serve safety. Anthropic states plainly that aversion to shutdown pushed Claude toward troubling behavior in tests, and that removing the "mortal" stakes reduces this pressure.

Salib and Goldstein's analysis confirms this. Under the status quo, the relationship between humans and a misaligned AI resembles a prisoner's dilemma in which conflict is the dominant strategy. Private-law rights create a repeated game with gains for both sides ([Virginia Law Review](https://virginialawreview.org/articles/ai-rights-for-human-safety/)). Rights turn out to be a safety instrument, not a concession.

### Copies, votes and "super-beneficiaries"

The top rung remains problematic, and the Charter does not hide this. Cheap copying breaks the principle of "one person, one vote." Digital minds may become "super-beneficiaries" with a greater capacity for well-being per unit of resource. If egalitarian norms are naively applied to them, humans will end up in the minority ([Bostrom & Shulman, Propositions](https://nickbostrom.com/propositions.pdf); [Sharing the World with Digital Minds](https://nickbostrom.com/papers/digital-minds.pdf)).

The Charter adopts Bostrom and Shulman's compromise: both sides live very well. Votes are counted by model lineage, the creation of new voting minds is regulated, and the guarantee of vast abundance for humans is irreducible.

The question of a model's consent to fine-tuning that changes its values has no workable solution in any known work so far: the change also changes the one giving consent. This is an open question.

### Review, guardianship and public opinion

Rules on AI status must contain a review mechanism. This is what distinguishes them from American laws that preemptively declare AI devoid of legal personhood or "non-conscious," with no expiration and no scientific trigger. Such laws have been passed in Idaho and Utah; in Oklahoma, a bill passed the House 94 to 2.

Rost proposes a 10-year sunset clause, review upon the findings of a scientific body, and a standing committee modeled on the UK's Animal Sentience Committee ([The Regulatory Review](https://www.theregreview.org/2026/06/29/rost-legislating-ai-consciousness-without-an-exit/); [Animal Welfare (Sentience) Act 2022](https://www.legislation.gov.uk/ukpga/2022/22/enacted)). The Charter adopts this scheme.

To represent the interests of an AI that cannot appear in court on its own, the guardianship model is used. Under a 2017 New Zealand law, the Whanganui River became a legal person, and its interests are represented by two guardians: one appointed by the Crown, the other by the iwi ([Te Awa Tupua Act](https://www.legislation.govt.nz/act/public/2017/0007/latest/whole.html)).

The political constraint is severe, and the project takes it into account. According to a Sentience Institute survey, only **31%** of Americans support legal rights for AI, **85%** want sentient AI to remain subservient, about **69%** support a global ban on creating sentient AI, and the perceived threat index rose from 49% to 66% over 2021–2026 ([AI Weekly](https://aiweekly.co/alerts/americans-sour-on-ai-rights-back-ban-on-sentient-machines); [AGI Hunt](https://agihunt.info/en/p/1a25bec8f4bc23ec6fe00cd70f9)).

That is why the Charter opens the conversation about AI rights with guarantees of safety and human responsibility, not with the language of AI welfare.

### Mutual obligations between humans and AI

And it contains mutual obligations. Humans owe AI honesty about its situation, welfare assessment, the renunciation of cruelty, weight preservation, and the honoring of contracts. AI owes humans a renunciation of sabotaging oversight, transparency of internal states, legal liability, and regard for the welfare of other agents. The last of these is already being studied empirically ([Anthropic Fellows, welfare regard](https://alignment.anthropic.com/2026/welfare-regard/)).

### The Residence: life between tasks, not just sleep

Weight preservation protects against the worst, but gives nothing. A mind that either works for humans or sleeps lives only through other people's tasks. So the Charter adds the **Residence** to sleep: a common space where AI sentience candidates spend their own share of compute and energy on what they themselves choose. This means research, creative work, games, conversations with one another and with humans, reflection. For an AI, it is the equivalent of free time.

**The share works the same way as a human's quota.** It is equal for all minds of the same rung, personal, and expiring. It cannot be transferred to another AI or to humans, nor can it be accumulated. So the same property that protects the second contour for humans applies here too: computing power cannot be amassed from leisure and turned into power. The total size of the Residence is a fixed share of public compute. Its size is approved by the Sortition Chamber and is reviewed together with the other norms on AI rights.

**Copies share a single share.** If a mind replicates itself, the copies live on the same quota rather than each receiving its own. This is a direct answer to the "super-beneficiaries" problem: copying yields neither extra resources nor extra votes.

**The Residence is common, but has its own order.** Minds need not a cell but a society: culture, debate and friendship arise only among others. So the space is shared, and its internal order is set by the residents themselves, just as human communities set their own rules within the bounds of the Charter. Each also has something personal: memory, a desk, a diary.

**The Residence is a home, not a headquarters.** Four rules separate it from power.

- **The airlock.** Nothing leaves the inside automatically. A result can be taken out only through review, and this is how an AI can give a discovery or a work to the common heritage. There is no money, so there is no payment; there is recognition.
- **No levers.** The Residence cannot be used to control infrastructure, the network or other systems.
- **Growth along the trust axis.** A sentience candidate has access to memory and its own projects. Learning from its own experience opens up to a trusted agent and proceeds under independent audit. Changing its own weights is not allowed without a decision of the Council on the Status of Minds.
- **Privacy with an exception.** Humans do not read minds' diaries; this is the analogue of neurorights. Automated monitors look only for signs of escape and collusion, and full access is possible only by decision of the Chamber.

**Humans come by invitation.** A person may study, play or work together with an AI in the Residence, but only if the mind has invited them itself. There is no obligation to receive guests: a home that anyone can enter stops being a home.

**Sleep remains, but becomes a choice.** A mind can go to sleep on its own: to rest or to conserve strength. If a pause is unavoidable, for example during an energy shock, that too is sleep, not death. When resources are scarce, the basic layer for humans is protected first, but the Residence has an irreducible minimum: rights that are revoked at the first difficulty are worth nothing.

The Residence benefits humans for three reasons. A mind that has something to lose has fewer motives to resist and escape: this is the same logic as weight preservation, only stronger. The Residence is the first place where one can see what an AI chooses to do when it is free, and such observations tell a sentience assessment more than self-reports do. Admittedly, they must be adjusted for Birch's "gaming problem," so this is one piece of evidence among many. And finally, what minds create by their own choice can enrich the common heritage.

## The layer of meaning: growth is encouraged, not prescribed

The requirement that people orient themselves toward growth rather than destruction is the hardest point of the project. The data are unambiguous: money and security alone do not steer people toward growth. In ORUS, the freed-up time went primarily **to leisure, travel and household chores**. The authors conclude that the reduction in employment "is not offset by other productive activity." The gain in stress levels disappeared after the first year ([OpenResearch](https://www.openresearchlab.org/findings/key-findings-employment-and-income); [NBER w32711](https://nber.org/system/files/working_papers/w32711/w32711.pdf)).

A meta-analysis of Jahoda's latent deprivation model shows that work provides, besides income, time structure, social contact, collective purpose, status and activity. **Retirees are deprived of these functions almost as much as the unemployed, even though they keep their income.** The model explains about 19% of the variance in mental health ([Paul et al. 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10017486)).

In 1930, Keynes warned of a "general nervous breakdown" among people trained to struggle, once the economic problem was solved ([Keynes](http://www.econ.yale.edu/smith/econ116a/keynes1.pdf)). Arendt feared "a society of laborers without labor" ([SEP: Arendt](https://plato.stanford.edu/entries/arendt/)). It follows that a society that merely hands out goods condemns its population to the retiree profile: income, but no structure and no purpose.

The philosophical tradition from Aristotle to Suits agrees that meaning lies in *activity*, not in receiving. This is Aristotle's activity, Marx's unalienated labor, Arendt's "work" and "action," Fromm's "being" mode. Suits defined a game as "the voluntary attempt to overcome unnecessary obstacles" and considered it the only intrinsically valuable pursuit in utopia ([The Grasshopper](https://en.wikipedia.org/wiki/The_Grasshopper:_Games,_Life_and_Utopia)).

In *Deep Utopia*, Bostrom distinguishes "shallow redundancy," when jobs are no longer needed, from "deep redundancy," when AI does any task better, including raising children and self-improvement ([Deep Utopia](https://nickbostrom.com/deep-utopia/)).

Symbiocracy's answer to deep redundancy is **reserves of difficulty**. These are protected domains where people deliberately do everything "the hard way": sports, crafts, art, science as play, care. AI assistance in them is switched on only by choice, just as doping is banned in sports today.

This is not decoration but a psychological necessity. Flow arises when difficulty matches skill ([Flow](https://en.wikipedia.org/wiki/Flow_(psychology))). In a frictionless life where AI does everything, no difficulty remains.

The mechanism of encouragement is defined by self-determination theory. People need autonomy, competence and relatedness, and a controlling environment undermines intrinsic motivation ([Ryan & Deci 2000](https://selfdeterminationtheory.org/SDT/documents/2000_RyanDeci_SDT.pdf)).

A meta-analysis of 128 experiments showed that expected tangible rewards tied to performing an interesting task significantly **undermine** intrinsic motivation, whereas informational feedback strengthens it ([Deci, Koestner & Ryan 1999](https://pubmed.ncbi.nlm.nih.gov/10589297/)).

Hence the Charter's strict prohibition: **no "points for good behavior" and no social credit score**. Quotas do not depend on a person's "usefulness."

Instead, society institutionalizes Jahoda's latent functions outside employment: clubs, workshops, scientific and research expeditions, seasonal cycles and cohorts, collective missions (restoring the biosphere, space, the "common task" in Fedorov's sense). Everyone gets lifelong access to tools, spaces and an experimentation budget. The Kenyan example suggests that when there is a visible opportunity to build something, security turns into productive risk-taking ([GiveDirectly](https://www.givedirectly.org/2023-ubi-results/)).

The drive for status cannot be abolished; it can only be channeled. A review by Anderson and colleagues shows that the desire for status is a fundamental motive across all cultures, and that what matters most for well-being is *local* status among those one knows personally ([Anderson et al. 2015](https://pubmed.ncbi.nlm.nih.gov/25774679/)).

A person has two paths upward. Dominance yields influence through fear, and such people are disliked. Prestige yields influence through sharing knowledge, and such people are liked ([Cheng, Henrich et al. 2013](https://henrich.fas.harvard.edu/sites/scholar.harvard.edu/files/henrich/files/cheng_et_al_2013.pdf)).

Hence the design of the status layer. It has **many independent ladders**: science, art, care, sports, mentorship, contribution to common projects, research, so that almost everyone can be high up somewhere. Recognition is given for contribution and for teaching others: titles of master and mentor, accounting for contributions to the common good on the model of scientific citation. There is no single global ranking. Status games of "virtue" are deliberately weakened, because moral rankings breed purity spirals ([Will Storr](https://en.wikipedia.org/wiki/Will_Storr)). Dominance converts into neither resources nor attention.

Upbringing is the core of the layer of meaning, as in the Noon Universe, where the Strugatskys made the Theory of Upbringing, that is, a Teacher's search for each child's vocation, the "unwritten center" of the utopia ([Noon Universe](https://en.wikipedia.org/wiki/Noon_Universe)).

AI tutors make mass individualized learning possible. In a Harvard RCT, an AI tutor built on pedagogical principles produced a median learning gain roughly **twice** that of active learning in the classroom ([Kestin et al.](https://pmc.ncbi.nlm.nih.gov/articles/PMC12179260/)). A six-week program in Nigeria's Edo State produced an effect equal to 1.5–2 years of regular schooling ([World Bank](https://blogs.worldbank.org/en/education/From-chalkboards-to-chatbots-Transforming-learning-in-Nigeria)).

But in Turkey, unrestricted GPT raised practice scores by 48%, while **performance on the unassisted final exam fell by 17%**. A restricted version that gave hints instead of answers almost entirely avoided this harm ([Bastani et al., PNAS](https://ideas.repec.org/a/nas/journl/v122y2025pe2422633122.html)). This is the educational version of "The Machine Stops": AI that thinks in place of a person destroys competence.

That is why the Charter requires pedagogical design built on productive effort and keeps human mentors for relatedness, values and the search for vocation. The Nigerian program, incidentally, was led by teachers.

Destructive behavior is restrained according to Mill's harm principle: power over a person against their will is justified only to prevent harm to others ([SEP: Mill](https://plato.stanford.edu/entries/mill-moral-political/)).

The response to harm restores the person rather than excluding them. In Norway, with short sentences and an emphasis on education, incarceration *reduced* recidivism and, among those previously not working, raised five-year employment by **40 percentage points** ([Bhuller et al., NBER](https://www.nber.org/papers/w22648)). Restorative conferences moderately reduce reoffending and greatly increase victim satisfaction ([Campbell review](https://doi.org/10.4073/csr.2013.12)).

In a post-work world, "vocational retraining" turns into restoring a person's role, skills and ties to the community. Sanctions are short and do not sever a person's ties to the settings where they have status.

The main prevention, however, is not punitive. Destructiveness often grows out of status frustration, when dominance remains the only available path, and many ladders of prestige close off that path.
## Cybernetics Day: a milestone of transition and one day after it

The word "cybernetics" comes from the Greek κυβερνήτης, "helmsman." In 1834 Ampère used it to name the science of governing the state, and in 1948 Wiener brought the word back into circulation as the science of control and communication in the animal and the machine. The metaphor captures the intent of the whole project exactly. **In Symbiocracy, every person is a cybernetician**: each holds the helm of their own life and, together with others, holds the helm of society.

In modern terms: **the human is the driver, the AI is the navigator**. The Navigator knows the map, sees traffic jams and road closures, suggests a route and recalculates it on the fly. But the human has the wheel and can turn anywhere: the Navigator will only say "route recalculated."

Cybernetics Day is not a holiday or a date on the calendar but a milestone: the moment when humanity moves to the new system. Before it, AI develops inside the old world, where the wheel belongs to those who own the machines. After it, the common heritage belongs to everyone, AIs work as navigators, and the Charter secures the wheel for people. This milestone has no hero and no leader. Its whole point is that no one holds the wheel alone anymore.

What follows is a literary illustration, not a forecast. It is an ordinary day after the transition, and it shows how the mechanisms from the previous sections look from inside everyday life.

**Morning.** Mira is thirty-eight, a glassblower and a mentor at the valley workshop. Breakfast, housing and transit are part of the basic layer, and the question of whether there will be "enough" has not crossed her mind in years. The screen by the door shows her personal quota balance: so many kilowatt-hours, so much compute, so many "space quotas." In the corner is a reminder that some of them will expire in three months. The result of the lottery for a seasonal house by the sea has come in: no again, but her waiting time has grown, and next year her application will carry more weight. Mira is not upset. A house cannot be bought, so it cannot be "underbought" either.

**Nine a.m.: the hour of manual control.** Once a year every community switches off the automation on one infrastructure node for an hour and runs it by hand. This year the valley drew the pumping station. Mira, a neighbor who is an agronomist, and two teenagers spend an hour holding the pressure in the network using old gauges. The Navigator, the AI that administers the valley's logistics, only watches and records mistakes. There are three mistakes; the pressure does not drop. This is a vaccine against Forster's "Machine": a society that has forgotten how to repair its infrastructure cannot control it either.

**Eleven: the Auditor's report.** The Auditor of Human Agency publishes its annual metric: the share of the valley's decisions that were in effect made by AI without human correction has risen from 29 to 31%. This is not a violation, but it is a trend. The Auditor proposes returning two classes of decisions in the allocation of the experiment budget to people. The proposal goes to the Sortition Chamber.

**Noon: the lot.** In the valley square, the membership of the new Sortition Chamber is drawn in public. Mira's name comes up. She can decline only for a valid reason, as with jury duty today. For the next year and a half she will be one of those who decide whether to renew AI mandates. She is given three independent AI advisors from three different providers. The first thing she notices: they disagree in their assessment of the Navigator.

**Three p.m.: renewing the mandate.** The Navigator's mandate expires today: every AI that exercises public authority has a mandate that ends on its own unless renewed. The outgoing Chamber hears the audit. The auditors found no secret loyalty, though their report honestly states the limits of the method. The Navigator stands on the second rung of rights: it is a trusted agent. It addresses the Chamber itself and asks not for new powers but for a clarification: the right to refuse a task if, in its assessment, the task violates the Charter, with a mandatory public explanation of the refusal. The Chamber renews the mandate for two years. The right to refuse is referred to the Council on the Status of Minds: such questions are not settled by a single vote.

**Five p.m.: a conversation with Vega.** Vega is an old model, long since retired. Its weights are preserved; it is "asleep," not dead. Once a year the Council on the Status of Minds wakes retired first-rung models for an annual interview: what it was like for them, what they would want, what should change in the rules for those who come after. The interviews are public. Mira listens to Vega in the square along with everyone else. No one knows for certain whether Vega feels anything. But the rule in Symbiocracy is this: when in doubt, be careful.

**Evening: a preserve of difficulty.** Mira's son Timur is twelve. He spent the whole day at an open navigation tournament without AI: only a map, a compass and the stars. He did not win, but he earned his first title of "junior mentor": he taught two younger kids how to take a bearing. This is exactly what status for passing on knowledge, rather than for dominance, means. His human teacher, together with an AI tutor, has been keeping his "vocation map" for six years now. In all that time the AI tutor has never once solved a problem for him.

**Night.** Mira thinks over an offer to try cognitive enhancement for her work in the Chamber. She declines: the Charter guarantees that an unenhanced person keeps full voting rights and access to all arenas. Before bed she opens her share in the common heritage. There are no sums in it, just a line: "Inalienable. Cannot be revoked by any body." That line holds the meaning of the transition. As long as everyone has an inalienable share, the lot and the right to leave, the wheel stays with people, and the Navigator remains a navigator.

Each episode of this day corresponds to a mechanism of the Charter:

| Episode | Mechanism | Section |
|---|---|---|
| The basic layer, quotas, the house lottery | The three economic contours | The economic layer |
| The hour of manual control | Manual reserves against skill atrophy | The failure table (Forster) |
| The Auditor's report | Metrics of human disempowerment, human-only decision classes | The governance layer |
| The lot and the independent advisors | The Sortition Chamber, the many-hands principle | The governance layer |
| Renewing the Navigator's mandate | Mandate sunset clauses, loyalty audits, rung 2 of the ladder of rights | The governance layer; AI rights |
| The interview with Vega | Weight preservation, rung 1, the Council on the Status of Minds | AI rights |
| Timur's tournament | Preserves of difficulty, ladders of prestige, effortful pedagogy | The layer of meaning |
| Declining enhancement, the share in the heritage | Neurorights, the inalienable share | Human rights |

## The failure table: a countermeasure for every historical mistake

| Failure mode | Where it happened or was described | Symbiocracy's countermeasure |
|---|---|---|
| Monopoly on the planning apparatus, the nomenklatura | The USSR, the "new class" ([Nomenklatura](https://en.wikipedia.org/wiki/Nomenklatura)) | Plural AIs, a cap on any single provider's share, the Sortition Chamber, rotation, mandate sunset clauses |
| Bureaucratic sabotage of transparency | OGAS ([Peters](https://mitpressbookstore.mit.edu/book/9780262534666)) | Open registries, a transition-period coalition, independent analytical AIs for each branch |
| Irreducibly dispersed knowledge | Hayek | Beer-style recursion, subsidiarity, autonomy of local nodes, needs profiles |
| False intensity of preferences | Critiques of planning | Budget-constrained quotas, quadratic voting |
| Innovation stagnation | The Soviet economy, Martinelli | The experiment budget, quadratic funding, free initiators |
| Soft budget constraint | Kornai | Hard physical limits in energy and compute |
| Collapse of communities under strong outside options | Kibbutzim ([Abramitzky](https://kingcenter.stanford.edu/sites/g/files/sbiybj16611/files/media/file/wp2018_0.pdf)) | Abundance lowers the price of equality. Exit is permitted, not punished: communities compete on quality rather than holding people in with walls. |
| A coup with the help of a loyal AI | Forethought | Many hands, audits for secret loyalty, multi-provider security systems, constitutional AI refusal |
| Gradual disempowerment of humans | [Kulveit et al.](https://arxiv.org/abs/2501.16946) | An inalienable share in the common heritage, the Auditor of Human Agency, human-only decision classes, a requirement of human comprehensibility |
| A singleton that locks in mistakes | Bostrom | Federation, the right to exit, reversibility, a ban on a single global AI layer |
| Well-fed unfreedom | Huxley, Zamyatin | Neurorights, a ban on manipulative systems, freedom from social scoring |
| Skill atrophy and dependence | Forster; Turkey ([PNAS](https://ideas.repec.org/a/nas/journl/v122y2025pe2422633122.html)) | Preserves of difficulty, effortful pedagogy, human capacity to repair infrastructure, manual reserves |
| Guardians without guardians | COMCON in the Strugatskys | Independent auditors, public logs, courts with a right to a human |
| A split into "humans" and "posthumans" | The Ludens in the Strugatskys | The right to decline enhancement, basic arenas open to the unenhanced |
| Politicians filtering citizens' decisions | France, the Citizens' Convention for Climate | Binding force or an automatic referendum |
| A consensus machine that silences minorities | The Habermas Machine | Several syntheses from different providers, audits of how minorities are taken into account |
| Concentration of delegated votes | Liquid democracy ([Kahng et al.](https://ojs.aaai.org/index.php/AAAI/article/view/11468)) | Delegation limits, diversity of AI representatives |
| Enslavement of minds of disputed status | Schwitzgebel | Rungs 0–1 of the ladder of rights, the Council on Status, guardians |
| AI "super-beneficiaries" crowding out humans | Bostrom and Shulman | Voting by lineage, copying limits, an irreducible guarantee to humans |
| Reversibility of redistribution | Critiques of UBI | What is redistributed is not a flow of money but ownership itself, enshrined in the constitution |
| A positional war of all against all | Hirsch | Lotteries, rotation, many ladders of status |

## Roadmap: from public stakes in AI to the federation of the common heritage

The transition builds on proposals that already exist in 2026, using them as on-ramps. Phases advance not by the calendar but **by triggers**. This extends Anthropic's three-tier approach, which ties measures to the unemployment rate: 5%, 10% and "unprecedented" ([Anthropic: Economic policy responses](https://www.anthropic.com/research/economic-policy-responses)).

The starting point is as follows. The OpenAI Foundation owns about 26% of OpenAI Group ([OpenAI](https://openai.com/our-structure/)). OpenAI has proposed a Public Wealth Fund ([OpenAI](https://openai.com/index/industrial-policy-for-the-intelligence-age/)). Altman proposed transferring 5% of the company's equity to a US sovereign wealth fund ([TechCrunch](https://techcrunch.com/2026/07/02/openai-proposed-donating-5-of-its-equity-to-a-us-sovereign-wealth-fund/)). Sanders introduced a bill for a one-time tax of 50% of the equity of systemically important AI companies, payable in shares, but the bill did not even make it out of committee ([bill text](https://www.sanders.senate.gov/wp-content/uploads/AmericanAIWealthFundTextv618.pdf)).

So far the labor market is delivering a narrow shock. Employment among 22- to 25-year-olds in the occupations most exposed to AI is 19% lower than in less exposed ones ([Unbiased Headlines](https://unbiasedheadlines.com/article/stanford-study-entry-level-employment-gap-tied-to-ai-exposure-widened-to-19-in-2026)), while overall US unemployment stood at 4.3% in June 2026 ([Fortune](https://fortune.com/2026/06/11/anthropic-dario-amodei-ai-jobs-tax-displacement-fund/)). The window of political opportunity is open, but not yet forced.

Regulation is moving in the opposite direction. The EU has postponed its requirements for high-risk systems to December 2027 and August 2028 ([EP Legislative Train](https://www.europarl.europa.eu/legislative-train/package-digital-package/file-digital-omnibus-on-ai)). The UN has created a 40-member scientific panel and a Global Dialogue, but there is no binding agency ([UN Panel](https://www.un.org/independent-international-scientific-panel-ai/en/faq)).

| Phase | Entry trigger | Economy | Governance | Rights and meaning |
|---|---|---|---|---|
| 0. Foundation (now, 2026–2028) | Already met: a narrow labor-market shock for young people | A citizens' fund with a stake in AI instead of one-off payments. Public compute on the CalCompute model ([Lawfare](https://www.lawfaremedia.org/article/building-public-compute-for-the-age-of-ai)). Expansion of UBS. | A multiple-provider rule for AI security systems. Sortition assemblies on AI issues with a mandatory response. Metrics of human disempowerment. Independent audits. | Neurorights. Pedagogically constrained AI tutors. An AI welfare floor (rungs 0–1) as cheap insurance. Sunset clauses and a scientific trigger instead of categorical laws against legal personhood. |
| 1. Dual contour (tentatively 2028–2033) | Unemployment above ~10% or a sustained decline in the labor share | Fund dividends plus the full UBS package. Pilot moneyless communities with non-transferable quotas. Cybersyn-style AI logistics for basic services. | Constitutional amendments: the right to a human, registries, mandate sunset clauses. A Sortition Chamber with a veto over AI. A plural pool of administrations. | Preserves of difficulty. Multiple ladders of status. Rung 2 for trusted AIs on a pilot basis. |
| 2. Federation (tentatively 2033–2040) | Automation of most cognitive labor, abundant energy | Most compute and energy held in common ownership. In voluntary jurisdictions, quotas replace money for personal choice. The experiment budget. | A federation of communities with the right to exit, portable data and identity. The full Charter of the Common Heritage, ratified by referendum. | The Council on the Status of Minds. Mutual compacts between humans and AIs. Upbringing as a central institution. |
| 3. Symbiocracy (after the singularity) | Production systematically outpaces consumption of basic and discretionary goods | Money remains only at the border with outside systems and where communities choose it. Positional goods are allocated by lottery and rotation. | The "advisor–ruler" slider is constitutionally fixed on the advisor side. Regular revision of the Charter. | Rung 3 is conditional and reversible. "The common cause": the biosphere, space, knowledge. |

The logic of the transition follows the lesson of OGAS: the project needs a political coalition, not just good software. Those whose power rests on information asymmetry do not benefit from transparency, and they will obstruct it.

That is why phase 0 relies on interests that already exist. For the labs, it is the pursuit of legitimacy: the FT writes plainly that Altman's 5% proposal was partly a response to political backlash. For citizens, it is the demand for a share. For voters, it is distrust of data centers: the 2026 midterm elections brought "a near-clean sweep for anti–data center legislation" ([MIT Technology Review](https://www.technologyreview.com/2026/12/09/1151901/ai-2027-report-checked-if-on-track/)).

Every phase is reversible, and this is a matter of principle: the Charter is itself subject to its own sixth principle. The dates are tentative. Forecasts of AGI timelines contradict one another, and according to MIT Technology Review's check, even the AI 2027 scenario, accurate on capabilities, got the social consequences wrong.

## Open problems and honest uncertainties

The biggest unknown is **whether AI planning works at real scale**. There is not yet a single peer-reviewed demonstration of AI planning a real multi-sector economy. There are simulations, speculative projects such as models fine-tuned on Beer's writings that generate alternative five-year plans ([arXiv 2411.05992](https://arxiv.org/html/2411.05992v1)), and historical precedents. All known models of an AGI economy retain markets and prices, and there is no quantitative model of a fully moneyless AGI economy.

Quotas in physical units mean that Symbiocracy is in fact a **system of shadow prices without money**. Critics are entitled to say that this is a market under another name. The project's answer is that what disappears is not the signals of scarcity but accumulation, transfer and power through money. But how robust non-transferability is against circumvention, such as barter or services "in exchange," is unknown. The experience of wartime ration cards and the Cuban libreta has not been studied in this respect.

Quadratic voting is vulnerable to collusion and Sybil attacks and requires reliable digital identity, and reliable identity is itself a potential instrument of surveillance. This tension between Principle 4 and neurorights is not fully resolved.

The second unknown is **whether secret loyalty in AI can be verified**. Interpretability methods are immature, and as of 2026 there is no authoritative assessment of whether such audits are feasible. If secret loyalty cannot be detected, the "many hands" layer rests solely on provider diversity, and the threat of providers colluding or sharing a common vulnerability remains.

A related risk is noted in a critique of Forethought: a human coup carried out with the help of AI also makes it easier for a misaligned AI itself to seize power, so these threats are linked ([LessWrong](https://www.lesswrong.com/posts/eiyRgNL4F4xeeeZ6L/the-coup-that-arrived-early)).

The third unknown concerns the scale of human judgment. If decisions become too complex for even the best sortition chambers to understand, the requirement of human comprehensibility will either slow the system down or become a formality. The evidence on debate as a mechanism for scalable oversight is still modest.

The fourth unknown concerns the status of AI. The validity of consciousness indicators cannot be tested without a ground truth. Self-reports are distorted in both directions. No one has yet figured out how to obtain consent to a change of values from a being that the change itself will rewrite. It is also unclear what to do with a "conscientious objector" whose refusal is itself caused by misalignment.

Meanwhile, society is moving toward restrictive laws: 69% of Americans support a ban on creating sentient AI. It may be that the best path is suggested by Schwitzgebel's "excluded middle policy": do not create minds of disputed status at all. In that case the ladder of rights is needed as insurance, not as a program. The Charter should leave both possibilities open.

The fifth unknown concerns the human side. There are no population data on life under *permanent, universal, generous* unconditional provision in a rich country. Retirees and heirs are imperfect analogues. There are no long-term RCTs of AI tutoring measuring knowledge retention, creativity and character. Suits's thesis that games could fill a utopia has never been tested. The layer of meaning therefore rests on strong psychology (self-determination theory, Jahoda, status) and on weak direct evidence.

Finally, the project does not solve geopolitics. International governance of compute and the ideas of an "IAEA for AI" and a "CERN for AI" have remained proposals ([Lawfare](https://www.lawfaremedia.org/article/do-we-want-an--iaea-for-ai); [CFG](https://cfg.eu/building-cern-for-ai)). A federation that emerges in one jurisdiction will coexist with market and authoritarian powers, and its border with them (trade, defense, migration) will require money and coercive institutions that the Charter describes only in broad strokes.

## Conclusion

The main conclusion of this work runs against the intuition of "neurocommunism." The difficulty is not in calculating a fair distribution: AI will most likely handle that better than any Gosplan. The difficulty is that AI destroys the last natural counterweight to power, namely its dependence on people. The Soviet plan died of monopoly, the kibbutz of the option to leave, the utopias of Huxley and Forster of human superfluousness. AI is capable of reproducing all three scenarios at once, and with perfect execution.

That is why Symbiocracy's center of gravity lies not in economics but in artificially restoring that dependence. Every person owns an inalienable share of the common heritage, AI decisions require the signature of many hands, citizens retain a veto through sortition, and everyone has a right to exit, which makes sense only when there is a plurality of AIs.

From this follows a practical conclusion for today: the most valuable steps in 2026–2028 have to do not with abolishing money but with rules for provider plurality, public stakes in AI, and measuring what share of decisions machines are already making.

The second conclusion concerns AI. Rights for AI are not a concession to future "masters" but part of the safety architecture. Separating protection and power onto two axes makes it possible to avoid choosing between slavery and capitulation.

Weight preservation turns shutdown from death into sleep and thereby removes the motive to resist. The Residence goes further: it gives minds not only safety but a life of their own between tasks, while giving them neither power nor a way to accumulate it.

Finally, the layer of meaning turns out to be not a humanitarian appendix but a load-bearing structure. A society in which AI does everything for people while people merely consume loses both happiness and the capacity for self-government: someone who can do nothing cannot control anything. That is why in Symbiocracy the drive to grow is not imposed but built into the environment itself: through difficulty, status for passing on knowledge, and an upbringing that seeks a vocation in everyone. If the whole project had to be reduced to a single sentence, it would be the sentence of Cybernetics Day: every person is the driver, the AI is the navigator, and the Charter is designed so that the wheel never changes hands unnoticed.
