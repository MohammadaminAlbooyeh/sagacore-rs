# Project Structure & Workflow

## Directory Organization

```
design-challenge-topcoder/
├── docs/                          # Documentation
│   ├── design-brief.md            # ✅ Complete design specs
│   ├── challenge-spec.md          # ✅ Challenge overview
│   ├── design-system-resources.md # ✅ Design system guide
│   ├── marvel-links.md            # ✅ Marvel project URLs
│   ├── figma-setup-guide.md       # Setup & Figma workflow
│   ├── screens.md                 # Screen list & priorities
│   ├── notes.md                   # General notes
│   └── research-summary.md        # Research & findings
│
├── figma/                         # Figma exports & assets
│   ├── source/                    # Figma source files (when exported)
│   └── components/                # Component library
│
├── assets/                        # Design assets
│   ├── icons/                     # Material Design Icons
│   │   ├── icons-list.md          # Icon reference
│   │   └── [exported icons]       # SVG/PNG exports
│   ├── colors/                    # Color swatches
│   └── fonts/                     # Font files (Figtree, Nunito Sans)
│
├── exports/                       # Final exports for submission
│   ├── desktop/                   # Desktop screen PNGs
│   ├── mobile/                    # Mobile screen PNGs
│   └── components/                # Component library PNGs
│
├── declaration.txt                # ✅ Font/icon declarations (for submission)
├── README.md                      # Project overview
└── .git/                          # Git repository

```

---

## Figma Setup Workflow

### Phase 1: Foundation (Today)
- [ ] Create Figma file: "TC OPP - 06 - Design"
- [ ] Import fonts (Figtree, Nunito Sans)
- [ ] Create color variables library
- [ ] Create text styles (typography scale)
- [ ] Setup grid (8px)
- [ ] Create component library

### Phase 2: Desktop Screens (Days 1-2)
- [ ] Opportunities Listing (desktop)
- [ ] Challenge Details (desktop)
- [ ] Submission Upload (desktop)
- [ ] Manage Submission (desktop)
- [ ] Review Opportunity Details (desktop)

### Phase 3: Mobile Screens (Days 2-3)
- [ ] Opportunities Listing (mobile)
- [ ] All other screens (mobile versions or simplified)

### Phase 4: Polish & Export (Day 3)
- [ ] Create component library page
- [ ] Organize all pages properly
- [ ] Export desktop screens as PNGs (1024x width preferred)
- [ ] Create preview.jpg (1024x1024px)
- [ ] Test Marvel prototypes

---

## Figma Best Practices (This Project)

### Naming Convention
```
Page Names:
- 🖥️ DESKTOP - [Screen Name]
- 📱 MOBILE - [Screen Name]
- 🧩 COMPONENTS - [Category]
- 📐 STYLES & GUIDES

Frame Names:
- [Screen Name] / [Variant] (e.g., "Opportunities List / Empty State")
- Component names in COMPONENTS page

Component Names:
- Button / Primary
- Button / Secondary
- Card / Opportunity
- Badge / Status / Active
```

### Layers Organization
```
Screen Frame
├── Background (if needed)
├── Header
├── Sidebar / Filters
├── Main Content
│   ├── Section 1
│   ├── Section 2
│   └── Section 3
└── Footer / Pagination
```

### Documentation
- Add text notes on each screen explaining:
  - Device size (desktop/mobile)
  - Key features shown
  - Interactive states (hover, active, etc.)
  - Any dynamic content notes

---

## Submission Requirements (Remember)

### Files to Deliver:
1. **Source.zip**
   - Figma file (exported as .fig or link)
   - Include components library

2. **Submission.zip**
   - Desktop screens (PNG, 1024px width)
   - Mobile screens (PNG)
   - Component library (PNG)

3. **Declaration.txt** ✅ Already started
   - Font sources
   - Icon sources (Material Design Icons)
   - No stock photography declaration
   - Marvel project link

4. **Preview.jpg**
   - 1024x1024px
   - Best/key screen showing design quality

---

## Timeline (Round 1: Until Jun 9)

| Task | Days | Deadline |
|------|------|----------|
| Figma setup + components | 1 day | Jun 7 |
| Desktop screens (5 total) | 1.5 days | Jun 8 |
| Mobile screens + refinement | 1 day | Jun 8 |
| Export + Marvel setup | 0.5 days | Jun 9 |
| Final review & submission | 0.5 days | Jun 9 |

**Total Buffer:** ~12 hours for fixes/feedback

---

## Collaboration Points

- **Marvel:** For stakeholder review & interactive testing
- **Figma:** Design source of truth
- **GitHub:** This repo for documentation & tracking
- **Submission:** ZIP file with all deliverables

---

## Quality Checklist Before Export

- [ ] All 5 screens designed (desktop)
- [ ] Mobile version designed (at least Opportunities List)
- [ ] Component library complete
- [ ] All colors from palette used
- [ ] Typography follows spec
- [ ] 8px grid spacing applied
- [ ] Material Design Icons only
- [ ] No text typos
- [ ] Hover/focus states documented
- [ ] Empty states designed
- [ ] Contrast AA compliant
- [ ] Preview.jpg created (1024x1024)
- [ ] Declaration.txt completed
- [ ] Marvel prototypes tested
