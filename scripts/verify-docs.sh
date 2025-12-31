#!/bin/bash
# Documentation Verification Script

echo "=== AST-Tensor Documentation Verification ==="
echo ""

# Check public documentation exists
echo "📄 Checking public documentation..."
files=(
    "README.md"
    "CHANGELOG.md"
    "releases/v0.1.0.md"
    "releases/RELEASE_TEMPLATE.md"
    "docs/README.md"
    "docs/DOCUMENTATION_STRUCTURE.md"
)

all_present=true
for file in "${files[@]}"; do
    if [ -f "$file" ]; then
        echo "  ✅ $file"
    else
        echo "  ❌ $file (missing)"
        all_present=false
    fi
done

echo ""

# Check internal docs are in place (but will be gitignored)
echo "📁 Checking internal documentation..."
internal_dirs=(
    "internal-docs/architecture"
    "internal-docs/api"
    "internal-docs/implementation"
    "internal-docs/benchmarks"
)

for dir in "${internal_dirs[@]}"; do
    if [ -d "$dir" ]; then
        count=$(find "$dir" -type f | wc -l)
        echo "  ✅ $dir ($count files)"
    else
        echo "  ❌ $dir (missing)"
        all_present=false
    fi
done

echo ""

# Check .gitignore
echo "🔒 Checking .gitignore..."
if grep -q "internal-docs/" .gitignore; then
    echo "  ✅ internal-docs/ is gitignored"
else
    echo "  ❌ internal-docs/ NOT in .gitignore"
    all_present=false
fi

echo ""

# Count documentation lines
echo "📊 Documentation Statistics:"
echo "  README.md:           $(wc -l < README.md) lines"
echo "  CHANGELOG.md:        $(wc -l < CHANGELOG.md) lines"
echo "  releases/v0.1.0.md:  $(wc -l < releases/v0.1.0.md) lines"
echo "  docs/README.md:      $(wc -l < docs/README.md) lines"

echo ""

# Check package.json metadata
echo "📦 Checking package.json metadata..."
if grep -q "98% precision" package.json; then
    echo "  ✅ Performance metrics in description"
else
    echo "  ❌ Performance metrics missing"
fi

if grep -q "\"rust\": \">=1.70.0\"" package.json; then
    echo "  ✅ Rust version specified"
else
    echo "  ❌ Rust version missing"
fi

echo ""

# Final status
if [ "$all_present" = true ]; then
    echo "✅ All documentation checks passed!"
    echo ""
    echo "Next steps:"
    echo "  1. Review content for accuracy"
    echo "  2. Update GitHub URLs (replace 'yourusername')"
    echo "  3. Ensure LICENSE file exists"
    echo "  4. Create CONTRIBUTING.md"
    echo "  5. Tag release: git tag v0.1.0"
    exit 0
else
    echo "❌ Some documentation checks failed"
    exit 1
fi
