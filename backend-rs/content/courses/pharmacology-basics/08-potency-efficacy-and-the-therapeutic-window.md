
# Potency, efficacy and the therapeutic window

Two drugs hitting the same target can differ in two independent ways.
**Potency** is *how much* drug is needed: a lower $EC_{50}$ (or $ED_{50}$) means
higher potency and a leftward-shifted curve. **Efficacy** is *how large* an
effect is achievable: a higher $E_{max}$ (a taller ceiling). A potent drug is
not necessarily a better drug — potency mostly affects the dose, while efficacy
and safety affect the clinical value.

Safety is framed by comparing the dose that helps with the dose that harms. The
**therapeutic index** is $TI = \frac{TD_{50}}{ED_{50}}$ (toxic vs effective
median dose). A large $TI$ (penicillin) is forgiving; a small one (warfarin,
digoxin, lithium) demands careful dosing and monitoring. The **therapeutic
window** is the concentration range above the minimum effective level but below
the toxic threshold.

```plot
{"title": "Effective vs toxic quantal curves (therapeutic window)", "xLabel": "log dose", "yLabel": "fraction of population responding", "xRange": [0,12], "yRange": [0,1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-4)))", "label": "therapeutic effect", "color": "#16a34a"}, {"expr": "1/(1+exp(-(x-8)))", "label": "toxic effect", "color": "#dc2626"}]}
```

**Next:** test your understanding of the basics.
